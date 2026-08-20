//! `okpcb-imix-gen` — deterministically author the IMIX non-routing design and
//! emit the frozen Phase 7 fixtures under `fixtures/imix/`.
//!
//! Routing is deliberately absent (a human task). Two runs produce byte-identical
//! fixtures. Usage:
//!
//! ```text
//! cargo run -p okpcb-imix-gen [--out fixtures/imix]
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use okpcb_core::checks::compute_checks;
use okpcb_imix_gen::design::{self, Design, PROJECT_NAME};
use okpcb_imix_gen::placement::verify_no_pad_collisions;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn pretty(value: &Value) -> String {
    let mut s = serde_json::to_string_pretty(value).expect("serialize");
    s.push('\n');
    s
}

/// A file to write under the fixture root, as `(relative_path, bytes)`.
struct File {
    path: String,
    bytes: Vec<u8>,
}

fn main() {
    let out = parse_out_dir();
    let design = design::build_design();

    // Verify the design in-process before freezing anything.
    let snap = design::reduce_in_process(&design);
    let checks = compute_checks(&snap, &design.catalog);
    assert_eq!(checks.erc.errors.len(), 0, "ERC must be clean: {:#?}", checks.erc.errors);
    assert_eq!(checks.placement.errors.len(), 0, "placement must be clean: {:#?}", checks.placement.errors);
    assert_eq!(checks.route.status, "incomplete", "setup must leave all nets unrouted");
    assert_eq!(checks.route.unrouted_nets.len(), 32, "all 32 nets unrouted");
    assert!(checks.route.airwires > 0, "airwires must be positive");

    let collisions = verify_no_pad_collisions(&snap, &design.catalog);
    assert!(collisions.is_empty(), "pad collisions: {collisions:#?}");

    // ---- Deterministic member lists. ----
    let mut assets: Vec<(String, Value)> = Vec::new();
    for fp in &design.footprints {
        let id = fp["id"].as_str().unwrap().to_string();
        assets.push((format!("assets/{id}.v1.json"), fp.clone()));
    }
    for pt in &design.part_types {
        let id = pt["id"].as_str().unwrap().to_string();
        assets.push((format!("assets/{id}.v1.json"), pt.clone()));
    }
    let mut requests: Vec<(String, Value)> = Vec::new();
    for (name, env) in design::batches(&design) {
        requests.push((
            format!("requests/{name}.json"),
            serde_json::to_value(env).expect("serialize envelope"),
        ));
    }

    // ---- Curated intent + frozen expected semantics. ----
    let intent = build_intent(&design);
    let expected = build_expected_semantics(&design, &checks);

    // ---- Assemble files (everything except manifest.json + api-script.jsonl). ----
    let mut files: Vec<File> = Vec::new();
    let mut manifest_files: BTreeMap<String, String> = BTreeMap::new();

    for (path, value) in assets.iter().chain(requests.iter()) {
        let bytes = pretty(value).into_bytes();
        manifest_files.insert(path.clone(), sha256_hex(&bytes));
        files.push(File { path: path.clone(), bytes });
    }
    for (path, bytes) in [
        ("intent.json", pretty(&intent).into_bytes()),
        ("expected-semantics.json", pretty(&expected).into_bytes()),
        ("README.md", readme().into_bytes()),
    ] {
        manifest_files.insert(path.to_string(), sha256_hex(&bytes));
        files.push(File { path: path.to_string(), bytes });
    }

    // manifest.json excludes itself and api-script.jsonl (the self-referential pair).
    let manifest = json!({
        "schema_version": 1,
        "name": PROJECT_NAME,
        "note": "SHA-256 of every fixture member except this file and api-script.jsonl, which reference each other (api-script.jsonl's meta carries this file's hash).",
        "files": manifest_files,
    });
    let manifest_bytes = pretty(&manifest).into_bytes();
    let manifest_sha256 = sha256_hex(&manifest_bytes);
    files.push(File { path: "manifest.json".to_string(), bytes: manifest_bytes });

    // api-script.jsonl references the manifest hash (no cycle: manifest omits it).
    let script = build_script(&assets, &requests, &manifest_sha256);
    files.push(File { path: "api-script.jsonl".to_string(), bytes: script.into_bytes() });

    // ---- Write everything. ----
    let root = Path::new(&out);
    std::fs::create_dir_all(root.join("assets")).expect("create assets dir");
    std::fs::create_dir_all(root.join("requests")).expect("create requests dir");
    for f in &files {
        std::fs::write(root.join(&f.path), &f.bytes).unwrap_or_else(|e| panic!("write {}: {e}", f.path));
    }

    println!("emitted {} fixture files to {}", files.len(), out);
    println!("revision: {}", snap.revision);
    println!("ERC: {} ({})", checks.erc.status, checks.erc.errors.len());
    println!("placement: {} ({})", checks.placement.status, checks.placement.errors.len());
    println!("route: {} unrouted={} airwires={}", checks.route.status, checks.route.unrouted_nets.len(), checks.route.airwires);
    println!("fab profile: {}", snap.fab.profile);
}

fn parse_out_dir() -> String {
    let mut out = "fixtures/imix".to_string();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" => out = args.next().expect("--out needs a value"),
            other => eprintln!("ignoring unknown argument `{other}`"),
        }
    }
    if let Ok(env) = std::env::var("OKPCB_IMIX_OUT") {
        out = env;
    }
    out
}

fn family_of(design: &Design, part_type: &str, variant: &str) -> String {
    design
        .part_types
        .iter()
        .find(|p| p["id"].as_str() == Some(part_type))
        .and_then(|pt| pt["package_variants"].as_array())
        .and_then(|vs| vs.iter().find(|v| v["id"].as_str() == Some(variant)))
        .and_then(|v| v["footprint"]["id"].as_str())
        .unwrap_or("?")
        .to_string()
}

const ANCHORS: [&str; 8] = [
    "part_output1",
    "part_v_supply1",
    "part_input1",
    "part_gnd1",
    "part_rv1",
    "part_rv2",
    "part_rv3",
    "part_rv4",
];

fn build_intent(design: &Design) -> Value {
    let mut front = 0i64;
    let mut back = 0i64;
    let mut parts_json: Vec<Value> = Vec::new();
    for spec in &design.parts {
        let (x, y, rot, side) = &design.placement[&spec.id];
        if side == "B" { back += 1; } else { front += 1; }
        parts_json.push(json!({
            "reference": spec.reference,
            "value": spec.value,
            "family": family_of(design, &spec.part_type, &spec.variant),
            "side": side,
            "position_um": { "x_um": x, "y_um": y },
            "rotation_mdeg": rot,
        }));
    }

    let nets_json: Vec<Value> = design
        .nets
        .iter()
        .map(|n| {
            let endpoints: Vec<String> = n.pins.iter().map(|(pid, pn)| format!("{pid}.{pn}")).collect();
            json!({ "id": n.id, "name": n.name, "class": n.class, "endpoints": endpoints })
        })
        .collect();

    let anchors_json: Vec<Value> = ANCHORS
        .iter()
        .map(|pid| {
            let (x, y, rot, side) = &design.placement[*pid];
            json!({
                "part_id": pid,
                "x_um": x,
                "y_um": y,
                "rotation_mdeg": rot,
                "side": side,
                "position_tolerance_um": 100,
                "orientation_tolerance_mdeg": 1000,
            })
        })
        .collect();

    let footprints_json: Vec<Value> = design
        .footprints
        .iter()
        .map(|fp| json!({ "id": fp["id"], "name": fp["name"], "version": 1, "digest": fp["digest"] }))
        .collect();

    let part_types_json: Vec<Value> = design
        .part_types
        .iter()
        .map(|pt| json!({ "id": pt["id"], "name": pt["name"], "version": 1, "digest": pt["digest"] }))
        .collect();

    let (nc_part, nc_pin) = okpcb_imix_gen::circuit::no_connect();

    json!({
        "schema_version": 1,
        "name": PROJECT_NAME,
        "inventory": {
            "total": 58,
            "front": front,
            "back": back,
            "by_family": { "resistor": 29, "capacitor": 18, "connector": 4, "potentiometer": 4, "opamp": 3 }
        },
        "parts": parts_json,
        "net_graph": nets_json,
        "no_connect": { "part_id": nc_part, "pin_number": nc_pin },
        "net_classes": [
            { "id": "audio", "track_width_um": 200, "clearance_um": 200, "via_diameter_um": 600, "via_drill_um": 300 },
            { "id": "power", "track_width_um": 400, "clearance_um": 200, "via_diameter_um": 600, "via_drill_um": 300 }
        ],
        "interface_anchors": anchors_json,
        "tolerances": { "position_um": 100, "orientation_mdeg": 1000 },
        "board": {
            "width_um": 30480,
            "height_um": 68580,
            "board_thickness_um": 1600,
            "layers": ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
        },
        "footprints": footprints_json,
        "part_types": part_types_json,
    })
}

fn build_expected_semantics(
    design: &Design,
    checks: &okpcb_contracts::wire::ChecksEnvelope,
) -> Value {
    let mut front = 0i64;
    let mut back = 0i64;
    for spec in &design.parts {
        if design.placement[&spec.id].3 == "B" { back += 1; } else { front += 1; }
    }
    json!({
        "schema_version": 1,
        "project": { "name": PROJECT_NAME, "schema_version": 2, "fab_profile": "jlcpcb" },
        "parts": { "count": 58, "front": front, "back": back },
        "nets": { "count": 32 },
        "net_classes": ["audio", "power"],
        "no_connects": [ { "part_id": "part_input1", "pin_number": "5" } ],
        "checks": {
            "erc_status": "pass",
            "erc_errors": 0,
            "placement_status": "pass",
            "placement_errors": 0,
            "route_status": "incomplete",
            "route_unrouted_nets": 32,
            "route_airwires": checks.route.airwires,
            "route_via_count": 0,
            "route_total_trace_um": 0
        },
        "board": {
            "layers": ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"],
            "board_thickness_um": 1600,
            "width_um": 30480,
            "height_um": 68580
        }
    })
}

/// Build the canonical `api-script.jsonl` body (UTF-8 JSON Lines).
fn build_script(
    assets: &[(String, Value)],
    requests: &[(String, Value)],
    manifest_sha256: &str,
) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut seq = 10u64;

    // meta line (no seq).
    lines.push(
        serde_json::to_string(&json!({
            "kind": "meta",
            "script_version": 1,
            "name": "imix-setup",
            "manifest_sha256": manifest_sha256,
        }))
        .expect("meta"),
    );

    // Asset POSTs.
    for (path, value) in assets {
        let id = path.trim_start_matches("assets/").trim_end_matches(".v1.json");
        let is_fp = path.starts_with("assets/fp-");
        let endpoint = if is_fp { "/api/v1/footprints" } else { "/api/v1/part-types" };
        let bytes = pretty(value).into_bytes();
        lines.push(
            serde_json::to_string(&json!({
                "kind": "request",
                "seq": seq,
                "id": format!("post-{id}"),
                "method": "POST",
                "path": endpoint,
                "body_file": path,
                "body_sha256": sha256_hex(&bytes),
                "expect_status": 201,
            }))
            .expect("asset request"),
        );
        seq += 10;
    }

    // Project create.
    lines.push(
        serde_json::to_string(&json!({
            "kind": "request",
            "seq": seq,
            "id": "create-project",
            "method": "POST",
            "path": "/api/v1/projects",
            "body": { "name": PROJECT_NAME },
            "expect_status": 201,
            "capture": { "project_id": "/id", "revision": "/revision" },
        }))
        .expect("create project"),
    );
    seq += 10;

    lines.push(assert_get(seq, "project-after-create", "/api/v1/projects/${project_id}"));
    seq += 10;

    // Operation batches + stage-boundary GETs.
    for (i, (path, value)) in requests.iter().enumerate() {
        let name = path.trim_start_matches("requests/").trim_end_matches(".json");
        let bytes = pretty(value).into_bytes();
        lines.push(
            serde_json::to_string(&json!({
                "kind": "request",
                "seq": seq,
                "id": name,
                "method": "POST",
                "path": "/api/v1/projects/${project_id}/ops",
                "body_file": path,
                "body_sha256": sha256_hex(&bytes),
                "expect_status": 200,
                "capture": { "revision": "/revision" },
            }))
            .expect("ops request"),
        );
        seq += 10;

        match i {
            0 => {
                lines.push(assert_get(seq, "checks-after-board-policy", "/api/v1/projects/${project_id}/checks"));
                seq += 10;
            }
            1 => {
                lines.push(assert_get(seq, "parts-after-circuit", "/api/v1/projects/${project_id}/parts"));
                seq += 10;
            }
            2 => {
                lines.push(assert_get(seq, "nets-after-circuit", "/api/v1/projects/${project_id}/nets"));
                seq += 10;
                lines.push(assert_get(seq, "checks-after-circuit", "/api/v1/projects/${project_id}/checks"));
                seq += 10;
            }
            3 => {
                lines.push(assert_get(seq, "board-after-placement", "/api/v1/projects/${project_id}/board"));
                seq += 10;
                lines.push(assert_get(seq, "checks-after-placement", "/api/v1/projects/${project_id}/checks"));
                seq += 10;
            }
            _ => {}
        }
    }

    // Final reads.
    lines.push(assert_get(seq, "checks-final", "/api/v1/projects/${project_id}/checks"));
    seq += 10;
    lines.push(assert_get(seq, "project-final", "/api/v1/projects/${project_id}"));

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn assert_get(seq: u64, id: &str, path: &str) -> String {
    serde_json::to_string(&json!({
        "kind": "assert",
        "seq": seq,
        "id": id,
        "method": "GET",
        "path": path,
        "expect_status": 200,
    }))
    .expect("assert")
}

fn readme() -> String {
    r#"# IMIX non-routing setup fixture

This directory is the frozen **non-routing** Phase 7 deliverable for the IMIX de
novo rebuild. It is generated deterministically by `cargo run -p okpcb-imix-gen`
and must be byte-identical across runs.

## Provenance boundary

- Every value here is authored **independently** from the reference board. The
  only reference-derived geometry is the eight §6.2 mechanical anchors
  (`part_output1`, `part_v_supply1`, `part_input1`, `part_gnd1`, `part_rv1`..`rv4`),
  recorded in `intent.json#/interface_anchors`.
- No `.kicad_*` file is parsed or imported, and no KiCad/golden geometry is
  transformed into operations (`docs/phase7-plan.md` §2).

## Net-count interpretation (`docs/phase7-plan.md` §1.1)

The reference has 33 non-empty net records; one is KiCad's singleton
`unconnected-(INPUT1-Pin_5-Pad5)`. The preferred, internally consistent model is
**32 `Circuit.net` objects plus one explicit no-connect** (`part_input1` pin `5`),
covering all 150 logical pins exactly once and keeping ERC clean.

## Replay

The canonical replay is `api-script.jsonl` (UTF-8 JSON Lines, data only). It is
replayed through the public HTTP API by the integration harness
`crates/api/tests/imix_setup_replay.rs`:

```text
cargo test -p okpcb-api imix_setup_replay
```

For a live server, use `scripts/replay-imix-setup.sh` (a thin curl runner with no
design logic):

```text
OKPCB_DB=/tmp/imix.sqlite OKPCB_BIND=127.0.0.1:8080 cargo run -p okpcb-api &
scripts/replay-imix-setup.sh http://127.0.0.1:8080 fixtures/imix
```

## Routing is intentionally absent

The old auto-router stalled on 4 nets (`docs/phase7-wp4-status.md`); routing is
now a **human-owned task**. This script deliberately emits **no** trace/via/
zone-intent/region operations. The resulting project is a fully placed,
ERC-clean, manufacturing-metadata-complete board with **all 32 nets unrouted**
(`route.status == "incomplete"`, airwires > 0).

After a human routes the board, run `okpcb-imix-finalize` to compute the inner
plane closure from the final copper, then export:

```text
cargo run -p okpcb-imix-gen --bin okpcb-imix-finalize -- \
    --project-id <id> --base-url http://127.0.0.1:8080
```

## Manifest convention

`manifest.json` lists the SHA-256 of every fixture member **except** itself and
`api-script.jsonl`. Those two reference each other (`api-script.jsonl`'s `meta`
line carries `manifest_sha256` = the hash of `manifest.json`), so hashing either
inside the other would be circular.

## Members

- `assets/*.v1.json` — the 7 footprints + 6 part types, exact fixture bytes.
- `requests/*.json` — the 5 reviewable operation batches.
- `api-script.jsonl` — the ordered public-HTTP replay.
- `expected-semantics.json` — normalized final-state assertions.
- `intent.json` — curated inventory, net graph, NC, anchors, tolerances.
"#
    .to_string()
}
