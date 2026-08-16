//! API operation commit/validate tests (plan §7.4).

mod support;

use axum::http::StatusCode;
use support::{get, post, test_app, validators};

fn create(rt: &tokio::runtime::Runtime, router: axum::Router) {
    rt.block_on(async {
        let resp = post(router, "/api/v1/projects", r#"{"name":"Start"}"#).await;
        assert_eq!(resp.status, StatusCode::CREATED);
    });
}

#[test]
fn commit_returns_exact_operation_result() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    create(&rt, router.clone());

    rt.block_on(async {
        let body = r#"{"op_id":"op_rename_1","author":"agent:test","expected_revision":0,"strict_drc":true,"operations":[{"type":"set_project_name","name":"Renamed"}]}"#;
        let resp = post(router, "/api/v1/projects/proj_000000/ops", body).await;
        assert_eq!(resp.status, StatusCode::OK);

        let value = resp.json();
        assert_eq!(value["project_id"], "proj_000000");
        assert_eq!(value["op_id"], "op_rename_1");
        assert_eq!(value["previous_revision"], 0);
        assert_eq!(value["revision"], 1);
        assert_eq!(value["persisted"], true);
        assert_eq!(value["replayed"], false);
        assert_eq!(value["diagnostic_delta"], serde_json::json!({"added": [], "removed": []}));
        assert_eq!(value["results"][0]["type"], "set_project_name");
        assert_eq!(value["results"][0]["object_ids"], serde_json::json!(["proj_000000"]));

        let issues = validators().operation_result.validate(&value);
        assert!(issues.is_empty(), "result must validate: {issues:?}");
    });
}

#[test]
fn retry_returns_replayed_true() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    create(&rt, router.clone());

    rt.block_on(async {
        let body = r#"{"op_id":"op_1","author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"N"}]}"#;
        let first = post(router.clone(), "/api/v1/projects/proj_000000/ops", body).await;
        assert_eq!(first.json()["replayed"], false);

        let second = post(router, "/api/v1/projects/proj_000000/ops", body).await;
        assert_eq!(second.status, StatusCode::OK);
        assert_eq!(second.json()["replayed"], true);
        assert_eq!(second.json()["revision"], 1);
    });
}

#[test]
fn stale_revision_returns_current_revision() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    create(&rt, router.clone());

    rt.block_on(async {
        let commit = r#"{"op_id":"op_1","author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"N"}]}"#;
        post(router.clone(), "/api/v1/projects/proj_000000/ops", commit).await;

        let stale = r#"{"op_id":"op_2","author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"X"}]}"#;
        let resp = post(router, "/api/v1/projects/proj_000000/ops", stale).await;
        assert_eq!(resp.status, StatusCode::CONFLICT);
        let err = resp.json()["error"].clone();
        assert_eq!(err["code"], "REVISION_CONFLICT");
        assert_eq!(err["path"], "/expected_revision");
        assert_eq!(err["current_revision"], 1);
    });
}

#[test]
fn reused_op_id_with_changed_content_conflicts() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    create(&rt, router.clone());

    rt.block_on(async {
        let first = r#"{"op_id":"op_1","author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"N"}]}"#;
        post(router.clone(), "/api/v1/projects/proj_000000/ops", first).await;

        let changed = r#"{"op_id":"op_1","author":"a","expected_revision":1,"strict_drc":false,"operations":[{"type":"set_project_name","name":"DIFFERENT"}]}"#;
        let resp = post(router, "/api/v1/projects/proj_000000/ops", changed).await;
        assert_eq!(resp.status, StatusCode::CONFLICT);
        assert_eq!(resp.json()["error"]["code"], "OP_ID_CONFLICT");
        assert_eq!(resp.json()["error"]["path"], "/op_id");
    });
}

#[test]
fn deferred_operation_returns_semantic_invalid() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    create(&rt, router.clone());

    rt.block_on(async {
        let body = r#"{"op_id":"op_bad","author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"add_trace","trace":{"id":"t1","net_id":"n1","layer":"F.Cu","width_um":200,"start":{"x_um":0,"y_um":0},"path":[{"kind":"line","to":{"x_um":1000,"y_um":0}}]}}]}"#;
        let resp = post(router, "/api/v1/projects/proj_000000/ops", body).await;
        assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
        let err = resp.json()["error"].clone();
        assert_eq!(err["code"], "SEMANTIC_INVALID");
        assert_eq!(err["path"], "/operations/0/type");
    });
}

#[test]
fn mixed_valid_deferred_batch_is_atomic() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    create(&rt, router.clone());

    rt.block_on(async {
        let body = r#"{"op_id":"op_mixed","author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"ShouldNotCommit"},{"type":"add_trace","trace":{"id":"t1","net_id":"n1","layer":"F.Cu","width_um":200,"start":{"x_um":0,"y_um":0},"path":[{"kind":"line","to":{"x_um":1000,"y_um":0}}]}}]}"#;
        let resp = post(router.clone(), "/api/v1/projects/proj_000000/ops", body).await;
        assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(resp.json()["error"]["path"], "/operations/1/type");

        // The valid leading item did not commit.
        let get = get(router, "/api/v1/projects/proj_000000").await;
        assert_eq!(get.json()["revision"], 0);
        assert_eq!(get.json()["name"], "Start");
    });
}

#[test]
fn validate_reports_candidate_revision_without_persisting() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    create(&rt, router.clone());

    rt.block_on(async {
        let body = r#"{"op_id":"op_val","author":"a","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"Dry"}]}"#;
        let resp = post(router.clone(), "/api/v1/projects/proj_000000/ops/validate", body).await;
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(resp.json()["revision"], 1);
        assert_eq!(resp.json()["previous_revision"], 0);
        assert_eq!(resp.json()["persisted"], false);

        // Nothing changed: head is still 0 and the name is unchanged.
        let get = get(router, "/api/v1/projects/proj_000000").await;
        assert_eq!(get.json()["revision"], 0);
        assert_eq!(get.json()["name"], "Start");
    });
}

#[test]
fn history_is_ascending_with_one_row_per_commit() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    create(&rt, router.clone());

    rt.block_on(async {
        for (i, name) in ["One", "Two"].iter().enumerate() {
            let body = format!(
                r#"{{"op_id":"op_{i}","author":"a","expected_revision":{i},"strict_drc":false,"operations":[{{"type":"set_project_name","name":"{name}"}}]}}"#
            );
            let resp = post(router.clone(), "/api/v1/projects/proj_000000/ops", &body).await;
            assert_eq!(resp.status, StatusCode::OK);
        }

        let resp = get(router, "/api/v1/projects/proj_000000/history").await;
        assert_eq!(resp.status, StatusCode::OK);
        let value = resp.json();
        assert_eq!(value["project_id"], "proj_000000");
        let envelopes = value["envelopes"].as_array().expect("array");
        assert_eq!(envelopes.len(), 2);
        assert_eq!(envelopes[0]["op_id"], "op_0");
        assert_eq!(envelopes[1]["op_id"], "op_1");

        let issues = validators().history_response.validate(&value);
        assert!(issues.is_empty(), "history must validate: {issues:?}");
    });
}
