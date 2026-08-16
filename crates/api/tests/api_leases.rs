//! API lease tests (plan §7.4, §6.7).

mod support;

use axum::http::StatusCode;
use support::{delete, get, post, test_app, validators};

#[test]
fn lease_acquire_get_and_release() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();

    rt.block_on(async {
        post(router.clone(), "/api/v1/projects", r#"{"name":"P"}"#).await;

        // Acquire.
        let acquire = post(
            router.clone(),
            "/api/v1/projects/proj_000000/lease",
            r#"{"author":"agent:a"}"#,
        )
        .await;
        assert_eq!(acquire.status, StatusCode::OK);
        assert_eq!(acquire.json()["author"], "agent:a");
        assert!(acquire.json()["acquired_at"].is_u64());
        assert!(acquire.json()["expires_at"].is_u64());
        let issues = validators().lease_state.validate(&acquire.json());
        assert!(issues.is_empty(), "lease state must validate: {issues:?}");

        // Get returns the active lease.
        let get_lease = get(router.clone(), "/api/v1/projects/proj_000000/lease").await;
        assert_eq!(get_lease.status, StatusCode::OK);
        assert_eq!(get_lease.json()["author"], "agent:a");

        // Release returns 204.
        let release = delete(
            router.clone(),
            "/api/v1/projects/proj_000000/lease?author=agent%3Aa",
        )
        .await;
        assert_eq!(release.status, StatusCode::NO_CONTENT);

        // After release, GET returns 204.
        let inactive = get(router, "/api/v1/projects/proj_000000/lease").await;
        assert_eq!(inactive.status, StatusCode::NO_CONTENT);
    });
}

#[test]
fn lease_conflict_on_foreign_operation() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();

    rt.block_on(async {
        post(router.clone(), "/api/v1/projects", r#"{"name":"P"}"#).await;
        post(
            router.clone(),
            "/api/v1/projects/proj_000000/lease",
            r#"{"author":"agent:a"}"#,
        )
        .await;

        // A different author cannot mutate.
        let body = r#"{"op_id":"op_1","author":"agent:b","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"N"}]}"#;
        let resp = post(router.clone(), "/api/v1/projects/proj_000000/ops", body).await;
        assert_eq!(resp.status, StatusCode::CONFLICT);
        assert_eq!(resp.json()["error"]["code"], "LEASE_CONFLICT");
        assert_eq!(resp.json()["error"]["path"], "/author");

        // The lease owner can mutate.
        let owner = r#"{"op_id":"op_2","author":"agent:a","expected_revision":0,"strict_drc":false,"operations":[{"type":"set_project_name","name":"N"}]}"#;
        let resp = post(router, "/api/v1/projects/proj_000000/ops", owner).await;
        assert_eq!(resp.status, StatusCode::OK);
    });
}

#[test]
fn release_with_no_lease_is_idempotent_204() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();

    rt.block_on(async {
        post(router.clone(), "/api/v1/projects", r#"{"name":"P"}"#).await;
        let resp = delete(
            router,
            "/api/v1/projects/proj_000000/lease?author=agent%3Aa",
        )
        .await;
        assert_eq!(resp.status, StatusCode::NO_CONTENT);
    });
}
