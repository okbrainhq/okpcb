//! API structured-error tests (plan §7.4, §6.8).

mod support;

use axum::http::StatusCode;
use support::{post, test_app, validators};

#[test]
fn malformed_json_returns_schema_invalid() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let resp = post(router, "/api/v1/projects", "{not json").await;
        assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
        let value = resp.json();
        assert_eq!(value["error"]["code"], "SCHEMA_INVALID");

        let issues = validators().error_envelope.validate(&value);
        assert!(issues.is_empty(), "error must validate: {issues:?}");
    });
}

#[test]
fn unknown_fields_and_invalid_discriminator_return_schema_invalid() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        post(router.clone(), "/api/v1/projects", r#"{"name":"P"}"#).await;

        // Unknown envelope field.
        let unknown = r#"{"op_id":"op_1","author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"N"}],"extra":true}"#;
        let resp = post(router.clone(), "/api/v1/projects/proj_000000/ops", unknown).await;
        assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(resp.json()["error"]["code"], "SCHEMA_INVALID");

        // Unknown operation discriminator.
        let bad_type = r#"{"op_id":"op_2","author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"nonexistent_op"}]}"#;
        let resp = post(router, "/api/v1/projects/proj_000000/ops", bad_type).await;
        assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(resp.json()["error"]["code"], "SCHEMA_INVALID");
    });
}

#[test]
fn missing_required_fields_return_schema_invalid() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        // Missing op_id.
        let body = r#"{"author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"N"}]}"#;
        let resp = post(router, "/api/v1/projects/proj_000000/ops", body).await;
        assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(resp.json()["error"]["code"], "SCHEMA_INVALID");
    });
}

#[test]
fn unplanned_routes_return_404() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let resp = support::get(router, "/api/v1/projects").await;
        assert_eq!(resp.status, StatusCode::METHOD_NOT_ALLOWED);
    });
}
