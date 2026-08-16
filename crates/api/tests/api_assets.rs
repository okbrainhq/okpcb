//! Asset endpoint tests (plan §3, §8).

mod support;

use std::path::PathBuf;

use axum::http::StatusCode;
use serde_json::Value;

use support::{get, post, test_app};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/phase3")
}

fn load(name: &str) -> String {
    std::fs::read_to_string(data_dir().join(name)).expect("read fixture")
}

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().expect("runtime")
}

#[test]
fn footprint_post_get_and_idempotent_retry() {
    let runtime = rt();
    let (router, _repo) = test_app();
    let body = load("footprint-two-pad-v1.json");

    runtime.block_on(async {
        let created = post(router.clone(), "/api/v1/footprints", &body).await;
        assert_eq!(created.status, StatusCode::CREATED);

        let retry = post(router.clone(), "/api/v1/footprints", &body).await;
        assert_eq!(retry.status, StatusCode::CREATED);
        assert_eq!(retry.body, created.body);

        let fetched = get(router, "/api/v1/footprints/fp_phase3_two_pad/versions/1").await;
        assert_eq!(fetched.status, StatusCode::OK);
        assert_eq!(fetched.body, created.body);
    });
}

#[test]
fn footprint_bad_digest_rejects_semantically() {
    let runtime = rt();
    let (router, _repo) = test_app();

    runtime.block_on(async {
        let mut obj: Value = serde_json::from_str(&load("footprint-two-pad-v1.json")).unwrap();
        obj["id"] = Value::String("fp_bad_digest".to_string());
        obj["digest"] = Value::String(format!("sha256:{}", "0".repeat(64)));
        let body = obj.to_string();

        let resp = post(router, "/api/v1/footprints", &body).await;
        assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(resp.json()["error"]["code"], "SEMANTIC_INVALID");
        assert_eq!(resp.json()["error"]["path"], "/digest");
    });
}

#[test]
fn part_type_post_and_conflict() {
    let runtime = rt();
    let (router, _repo) = test_app();

    runtime.block_on(async {
        // Post the footprint first.
        let fp = load("footprint-two-pad-v1.json");
        assert_eq!(
            post(router.clone(), "/api/v1/footprints", &fp).await.status,
            StatusCode::CREATED
        );

        let pt = load("part-type-buffer-v1.json");
        let created = post(router.clone(), "/api/v1/part-types", &pt).await;
        assert_eq!(created.status, StatusCode::CREATED);

        // Same identity, different content -> conflict.
        let mut conflict: Value = serde_json::from_str(&pt).unwrap();
        conflict["name"] = Value::String("Conflicting".to_string());
        let digest = okpcb_contracts::asset_digest::compute_asset_digest(&conflict).unwrap();
        conflict["digest"] = Value::String(digest);

        let resp = post(router, "/api/v1/part-types", &conflict.to_string()).await;
        assert_eq!(resp.status, StatusCode::CONFLICT);
        assert_eq!(resp.json()["error"]["code"], "ASSET_VERSION_CONFLICT");
    });
}

#[test]
fn unknown_asset_get_is_404() {
    let runtime = rt();
    let (router, _repo) = test_app();
    runtime.block_on(async {
        let resp = get(router, "/api/v1/footprints/fp_missing/versions/1").await;
        assert_eq!(resp.status, StatusCode::NOT_FOUND);
    });
}
