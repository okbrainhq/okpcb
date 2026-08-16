//! Checks endpoint tests (plan §6, §8).

mod support;

use std::path::PathBuf;

use axum::Router;
use axum::http::StatusCode;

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

async fn seed(router: &Router) {
    assert_eq!(
        post(
            router.clone(),
            "/api/v1/footprints",
            &load("footprint-two-pad-v1.json")
        )
        .await
        .status,
        StatusCode::CREATED
    );
    assert_eq!(
        post(
            router.clone(),
            "/api/v1/part-types",
            &load("part-type-buffer-v1.json")
        )
        .await
        .status,
        StatusCode::CREATED
    );
    assert_eq!(
        post(router.clone(), "/api/v1/projects", r#"{"name":"P"}"#)
            .await
            .status,
        StatusCode::CREATED
    );
    let pt1 = serde_json::from_str::<serde_json::Value>(&load("part-type-buffer-v1.json"))
        .expect("parse pt");
    let digest = pt1["digest"].as_str().unwrap();
    let body = format!(
        r#"{{"op_id":"op1","author":"a","expected_revision":0,"strict_drc":false,"operations":[
            {{"type":"add_net_class","net_class":{{"id":"signal","track_width_um":200,"clearance_um":200,"via_diameter_um":600,"via_drill_um":300,"layer_preference":["F.Cu","B.Cu"]}}}},
            {{"type":"add_part","part":{{"id":"part_u1","reference":"U1","value":"BUFFER","part_type":{{"id":"pt_phase3_buffer","version":1,"digest":"{digest}"}},"package_variant_id":"pkg_two_pad"}}}},
            {{"type":"add_net","net":{{"id":"net_signal","name":"SIGNAL","net_class_id":"signal","pins":[{{"part_id":"part_u1","pin_number":"1"}},{{"part_id":"part_u1","pin_number":"2"}}]}}}}
        ]}}"#
    );
    assert_eq!(
        post(router.clone(), "/api/v1/projects/proj_000000/ops", &body)
            .await
            .status,
        StatusCode::OK
    );
}

#[test]
fn checks_endpoint_returns_frozen_envelope() {
    let runtime = rt();
    let (router, _repo) = test_app();
    runtime.block_on(async {
        seed(&router).await;
        let resp = get(router, "/api/v1/projects/proj_000000/checks").await;
        assert_eq!(resp.status, StatusCode::OK);
        let body = resp.json();
        assert_eq!(body["project_id"], "proj_000000");
        assert_eq!(body["revision"], 1);
        assert!(body["erc"].is_object());
        assert!(body["placement"].is_object());
        assert!(body["drc"].is_object());
        assert!(body["route"].is_object());
        assert!(body["fab"].is_object());
        // The net SIGNAL connects an output to an input: ERC passes.
        assert_eq!(body["erc"]["status"], "pass");
    });
}

#[test]
fn empty_project_checks_report_complete_route() {
    let runtime = rt();
    let (router, _repo) = test_app();
    runtime.block_on(async {
        assert_eq!(
            post(router.clone(), "/api/v1/projects", r#"{"name":"P"}"#)
                .await
                .status,
            StatusCode::CREATED
        );
        let resp = get(router, "/api/v1/projects/proj_000000/checks").await;
        assert_eq!(resp.json()["route"]["status"], "complete");
    });
}
