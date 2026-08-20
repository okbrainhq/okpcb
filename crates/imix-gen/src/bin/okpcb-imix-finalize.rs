//! `okpcb-imix-finalize` — finalize a human-routed IMIX project.
//!
//! Given a project that a human has routed (traces/vias present), this reads the
//! project snapshot over HTTP, computes the inner-plane antipads from the FINAL
//! copper (foreign PTH pads, NPTH holes, and foreign vias), and emits the plane
//! closure operations (`In1.Cu` GND + `In2.Cu` V_SUPPLY zone intents and
//! `ConductiveRegion` planes with square antipad holes) as a single operation
//! envelope, ready to POST. It also prints the final checks (route, DRC, fab).
//!
//! Usage:
//!
//! ```text
//! cargo run -p okpcb-imix-gen --bin okpcb-imix-finalize -- \
//!     --project-id <id> --base-url http://127.0.0.1:8080
//! ```

use std::io::{Read, Write};
use std::net::TcpStream;

use okpcb_core::checks::compute_checks;
use okpcb_contracts::wire::{OperationEnvelope, ProjectSnapshot};
use okpcb_imix_gen::design;
use okpcb_imix_gen::planes::plane_ops;

const PLANE_OP_ID: &str = "op_imix_planes_001";
const PLANE_AUTHOR: &str = "agent:finalize";

fn main() {
    let (project_id, base_url) = parse_args();
    let body = match http_get(&base_url, &format!("/api/v1/projects/{project_id}")) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: GET /api/v1/projects/{project_id}: {e}");
            std::process::exit(1);
        }
    };
    let snapshot: ProjectSnapshot = match serde_json::from_str(&body) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: project `{project_id}` response is not a valid snapshot: {e}");
            std::process::exit(1);
        }
    };

    let design = design::build_design();

    // The design is frozen: every part's asset ref must match the rebuilt catalog.
    for part in &snapshot.circuit.parts {
        if design.catalog.resolve_part_type(&part.part_type).is_none() {
            panic!(
                "part `{}` references part type `{}` (digest {}) not present in the frozen design",
                part.id, part.part_type.id, part.part_type.digest
            );
        }
    }

    let ops = plane_ops(&snapshot, &design.catalog);
    let envelope = OperationEnvelope {
        op_id: PLANE_OP_ID.to_string(),
        author: PLANE_AUTHOR.to_string(),
        expected_revision: snapshot.revision,
        strict_drc: false,
        operations: ops,
    };

    let checks = compute_checks(&snapshot, &design.catalog);

    // Emit the plane envelope on stdout (ready to POST), diagnostics on stderr.
    let json = serde_json::to_string_pretty(&envelope).expect("serialize envelope");
    println!("{json}");

    eprintln!("project: {project_id} (revision {})", snapshot.revision);
    eprintln!("route: {} unrouted={} airwires={} vias={}",
        checks.route.status, checks.route.unrouted_nets.len(), checks.route.airwires, checks.route.via_count);
    eprintln!("DRC: {} ({} errors)", checks.drc.status, checks.drc.errors.len());
    eprintln!("fab: {} ({} errors, {} warnings)", checks.fab.status, checks.fab.errors.len(), checks.fab.warnings.len());
    eprintln!();
    eprintln!("apply with:");
    eprintln!("  curl -sS -X POST '{base_url}/api/v1/projects/{project_id}/ops' \\");
    eprintln!("    -H 'content-type: application/json' --data-binary @planes.json");
    eprintln!("then export:");
    eprintln!("  GET {base_url}/api/v1/projects/{project_id}/export/bom.csv");
    eprintln!("  GET {base_url}/api/v1/projects/{project_id}/export/cpl.csv");
    eprintln!("  GET {base_url}/api/v1/projects/{project_id}/export/gerber.zip");
}

fn parse_args() -> (String, String) {
    let mut project_id: Option<String> = None;
    let mut base_url = "http://127.0.0.1:8080".to_string();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--project-id" => project_id = Some(args.next().expect("--project-id needs a value")),
            "--base-url" => base_url = args.next().expect("--base-url needs a value"),
            other => eprintln!("ignoring unknown argument `{other}`"),
        }
    }
    let project_id = project_id.expect("--project-id is required");
    (project_id, base_url.trim_end_matches('/').to_string())
}

/// Minimal synchronous HTTP/1.1 GET (loopback dev tool). Handles `Content-Length`
/// and `Transfer-Encoding: chunked`.
fn http_get(base_url: &str, path: &str) -> Result<String, String> {
    let rest = base_url
        .strip_prefix("http://")
        .ok_or_else(|| "only http:// base URLs are supported".to_string())?;
    let (host, port) = match rest.split_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().map_err(|e| e.to_string())?),
        None => (rest, 80u16),
    };

    let mut stream = TcpStream::connect((host, port)).map_err(|e| format!("connect {host}:{port}: {e}"))?;
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\nAccept: application/json\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).map_err(|e| format!("write: {e}"))?;

    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).map_err(|e| format!("read: {e}"))?;

    let sep = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "malformed HTTP response (no header/body separator)".to_string())?;
    let headers = String::from_utf8_lossy(&buf[..sep]).to_string();
    let body = &buf[sep + 4..];

    let status = headers
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("?");
    if status != "200" {
        return Err(format!("HTTP {status}: {}", String::from_utf8_lossy(body)));
    }

    let body_text = if headers.to_ascii_lowercase().contains("transfer-encoding: chunked") {
        dechunk(body)?
    } else {
        String::from_utf8(body.to_vec()).map_err(|e| format!("utf8 body: {e}"))?
    };
    Ok(body_text)
}

fn dechunk(body: &[u8]) -> Result<String, String> {
    let mut out = Vec::new();
    let mut i = 0usize;
    loop {
        let mut j = i;
        while j + 1 < body.len() && !(body[j] == b'\r' && body[j + 1] == b'\n') {
            j += 1;
        }
        let size_line = String::from_utf8_lossy(&body[i..j]);
        let size_hex = size_line.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_hex, 16).map_err(|e| format!("chunk size: {e}"))?;
        if size == 0 {
            break;
        }
        i = j + 2;
        if i + size > body.len() {
            return Err("truncated chunk".to_string());
        }
        out.extend_from_slice(&body[i..i + size]);
        i += size + 2; // skip trailing CRLF
    }
    String::from_utf8(out).map_err(|e| format!("utf8 body: {e}"))
}
