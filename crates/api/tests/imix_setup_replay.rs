//! IMIX non-routing setup replay harness.
//!
//! Replays `fixtures/imix/api-script.jsonl` strictly through the public HTTP
//! routes (the real Axum router, via the same in-process harness every other
//! `api_*.rs` test uses) against a fresh in-memory repository with pinned
//! project IDs, then asserts the frozen `expected-semantics.json`.
//!
//! The replay performs no design logic: it is a deterministic interpreter of the
//! recorded data, verifying manifest/body hashes, record shape, sequence, and
//! every response status before the semantic assertions.

mod support;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use axum::http::{Method, StatusCode};
use serde_json::Value;
use sha2::{Digest, Sha256};
use support::{send, test_app};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/imix")
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn read_fixture(rel: &str) -> Vec<u8> {
    std::fs::read(fixtures_dir().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn read_json(rel: &str) -> Value {
    let bytes = read_fixture(rel);
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("parse {rel}: {e}"))
}

fn expect_keys(obj: &serde_json::Map<String, Value>, allowed: &[&str]) {
    for key in obj.keys() {
        assert!(
            allowed.contains(&key.as_str()),
            "unexpected field `{key}` in record {obj:?}"
        );
    }
}

/// Resolve a JSON pointer like `/id` or `/revision` to a string.
fn pointer_to_string(value: &Value, ptr: &str) -> String {
    let mut cur = value;
    for seg in ptr.trim_start_matches('/').split('/') {
        if seg.is_empty() {
            continue;
        }
        cur = cur.get(seg).unwrap_or_else(|| panic!("pointer `{ptr}` missing at `{seg}` in {value:?}"));
    }
    match cur {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

fn substitute(path: &str, captures: &BTreeMap<String, String>) -> String {
    let mut out = path.to_string();
    for (k, v) in captures {
        out = out.replace(&format!("${{{k}}}"), v);
    }
    assert!(
        !out.contains("${"),
        "unresolved substitution in path `{out}`"
    );
    out
}

/// Replay the script. `project_json` is the byte-exact final project snapshot
/// (the determinism target); `checks` is the parsed final checks envelope.
struct Replay {
    project_json: String,
    checks: Value,
}

async fn replay(router: axum::Router) -> Replay {
    // 1. Verify the manifest (every listed member's SHA-256).
    let manifest = read_json("manifest.json");
    assert_eq!(manifest["schema_version"], 1);
    let files = manifest["files"].as_object().expect("manifest.files");
    for (rel, digest) in files {
        let bytes = read_fixture(rel);
        let actual = sha256_hex(&bytes);
        assert_eq!(
            actual,
            digest.as_str().expect("digest"),
            "manifest hash mismatch for {rel}"
        );
    }

    // 2. Parse the script.
    let script_bytes = read_fixture("api-script.jsonl");
    let script = String::from_utf8(script_bytes).expect("script utf8");
    let mut lines = Vec::new();
    for line in script.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("JSONL line: {e}: {line}"));
        lines.push(value);
    }

    // 3. Meta line.
    let meta = &lines[0];
    expect_keys(meta.as_object().expect("meta object"), &["kind", "script_version", "name", "manifest_sha256"]);
    assert_eq!(meta["kind"], "meta");
    assert_eq!(meta["script_version"], 1);
    let manifest_sha256 = sha256_hex(&read_fixture("manifest.json"));
    assert_eq!(
        meta["manifest_sha256"].as_str().expect("manifest_sha256"),
        manifest_sha256,
        "meta manifest_sha256 must equal the manifest file hash"
    );

    // 4. Replay requests/asserts in order.
    let mut captures: BTreeMap<String, String> = BTreeMap::new();
    let mut expected_seq = 10u64;
    let mut final_project_json = String::new();
    let mut final_checks = Value::Null;

    for record in &lines[1..] {
        let obj = record.as_object().expect("record object");
        let kind = obj["kind"].as_str().expect("kind");
        match kind {
            "request" => {
                expect_keys(
                    obj,
                    &["kind", "seq", "id", "method", "path", "expect_status", "body", "body_file", "body_sha256", "capture"],
                );
            }
            "assert" => {
                expect_keys(obj, &["kind", "seq", "id", "method", "path", "expect_status"]);
            }
            other => panic!("unknown record kind `{other}`"),
        }

        let seq = obj["seq"].as_u64().expect("seq");
        assert_eq!(seq, expected_seq, "gapped/duplicate seq (expected {expected_seq})");
        expected_seq += 10;

        let method = match obj["method"].as_str().expect("method") {
            "POST" => Method::POST,
            "GET" => Method::GET,
            other => panic!("unsupported method `{other}`"),
        };
        let path = substitute(obj["path"].as_str().expect("path"), &captures);
        let expect_status = StatusCode::from_u16(
            obj["expect_status"].as_u64().expect("expect_status") as u16,
        )
        .expect("valid status");

        // Body: body_file (with hash) or inline body.
        let body: Option<String> = if let Some(body_file) = obj.get("body_file") {
            let rel = body_file.as_str().expect("body_file");
            let bytes = read_fixture(rel);
            if let Some(h) = obj.get("body_sha256") {
                assert_eq!(sha256_hex(&bytes), h.as_str().expect("body_sha256"), "body hash mismatch for {rel}");
            }
            Some(String::from_utf8(bytes).expect("body utf8"))
        } else if let Some(b) = obj.get("body") {
            Some(serde_json::to_string(b).expect("serialize inline body"))
        } else {
            None
        };

        let resp = send(router.clone(), method.clone(), &path, body.as_deref()).await;
        assert_eq!(
            resp.status,
            expect_status,
            "record {} (seq {seq}) {method} {path}: got {} expected {expect_status}, body: {}",
            obj["id"].as_str().unwrap_or("?"),
            resp.status,
            resp.body,
        );

        // Capture declared JSON pointers.
        if let Some(cap) = obj.get("capture") {
            let resp_json: Value = serde_json::from_str(&resp.body)
                .unwrap_or_else(|e| panic!("response not JSON for {path}: {e}"));
            for (var, ptr) in cap.as_object().expect("capture object") {
                let p = ptr.as_str().expect("capture pointer");
                captures.insert(var.clone(), pointer_to_string(&resp_json, p));
            }
        }

        // Remember the final project/checks bodies for the determinism check.
        if obj["id"] == "project-final" {
            final_project_json = resp.body.clone();
        }
        if obj["id"] == "checks-final" {
            final_checks = serde_json::from_str(&resp.body).expect("checks-final JSON");
        }
    }

    assert!(captures.contains_key("project_id"), "project_id never captured");
    Replay { project_json: final_project_json, checks: final_checks }
}

#[test]
fn replays_setup_script_and_asserts_semantics() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let replay = replay(router.clone()).await;

        let project_id = "proj_000000".to_string();
        let expected = read_json("expected-semantics.json");

        // ---- Project (name, fab profile, no-connects). ----
        let project: Value = serde_json::from_str(&replay.project_json).expect("project json");
        assert_eq!(project["name"], expected["project"]["name"]);
        assert_eq!(project["fab"]["profile"], expected["project"]["fab_profile"]);
        assert_eq!(
            project["circuit"]["no_connects"],
            expected["no_connects"],
            "no-connect set"
        );

        // ---- Parts / nets. ----
        let parts: Value = send(router.clone(), Method::GET, &format!("/api/v1/projects/{project_id}/parts"), None).await.json();
        assert_eq!(parts["parts"].as_array().unwrap().len(), expected["parts"]["count"].as_u64().unwrap() as usize);

        let nets: Value = send(router.clone(), Method::GET, &format!("/api/v1/projects/{project_id}/nets"), None).await.json();
        assert_eq!(nets["nets"].as_array().unwrap().len(), expected["nets"]["count"].as_u64().unwrap() as usize);
        let net_class_ids: Vec<String> = nets["net_classes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(net_class_ids, expected["net_classes"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>());

        // ---- Board (layers, thickness, front/back). ----
        let board: Value = send(router.clone(), Method::GET, &format!("/api/v1/projects/{project_id}/board"), None).await.json();
        let layers: Vec<String> = board["board"]["stackup"]["layers"]
            .as_array().unwrap().iter().map(|l| l["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(layers, expected["board"]["layers"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>());
        assert_eq!(board["board"]["stackup"]["board_thickness_um"], expected["board"]["board_thickness_um"]);

        let mut front = 0;
        let mut back = 0;
        for p in board["board"]["placements"].as_array().unwrap() {
            if p["side"] == "B" { back += 1; } else { front += 1; }
        }
        assert_eq!(front, expected["parts"]["front"].as_u64().unwrap() as usize);
        assert_eq!(back, expected["parts"]["back"].as_u64().unwrap() as usize);

        // ---- Checks. ----
        let checks = &replay.checks;
        let c = &expected["checks"];
        assert_eq!(checks["erc"]["status"], c["erc_status"]);
        assert_eq!(checks["erc"]["errors"].as_array().unwrap().len(), c["erc_errors"].as_u64().unwrap() as usize);
        assert_eq!(checks["placement"]["errors"].as_array().unwrap().len(), c["placement_errors"].as_u64().unwrap() as usize);
        assert_eq!(checks["route"]["status"], c["route_status"]);
        assert_eq!(checks["route"]["unrouted_nets"].as_array().unwrap().len(), c["route_unrouted_nets"].as_u64().unwrap() as usize);
        assert_eq!(checks["route"]["airwires"], c["route_airwires"]);
        assert!(checks["route"]["airwires"].as_i64().unwrap() > 0, "airwires must be positive");
        assert_eq!(checks["route"]["via_count"], c["route_via_count"]);
        assert_eq!(checks["route"]["total_trace_um"], c["route_total_trace_um"]);
    });
}

#[test]
fn replay_is_deterministic_across_two_fresh_servers() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router_a, _a) = test_app();
        let (router_b, _b) = test_app();
        let a = replay(router_a).await;
        let b = replay(router_b).await;
        assert_eq!(a.project_json, b.project_json, "final project snapshot must be byte-identical");

        // The checks envelope's deterministic sections must match. The `fab`
        // section is excluded: on an unrouted board `GET /checks` merges the
        // independent parse-back diagnostics, whose error *ordering* is not
        // guaranteed stable (a pre-existing fab-check property, not part of this
        // setup deliverable).
        for section in ["erc", "placement", "route"] {
            assert_eq!(a.checks[section], b.checks[section], "checks section `{section}` must be byte-identical");
        }
    });
}
