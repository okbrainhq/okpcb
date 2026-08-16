//! API project lifecycle tests (plan §7.4).

mod support;

use axum::http::StatusCode;
use support::{get, post, test_app, validators};

#[test]
fn create_returns_201_valid_empty_snapshot() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let resp = post(router, "/api/v1/projects", r#"{"name":"Phase 2 project"}"#).await;
        assert_eq!(resp.status, StatusCode::CREATED);

        let body = resp.json();
        assert_eq!(body["id"], "proj_000000");
        assert_eq!(body["revision"], 0);
        assert_eq!(body["name"], "Phase 2 project");
        assert_eq!(body["schema_version"], 2);

        let issues = validators().project_snapshot.validate(&body);
        assert!(issues.is_empty(), "snapshot must validate: {issues:?}");
    });
}

#[test]
fn get_returns_exact_etag() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let created = post(router.clone(), "/api/v1/projects", r#"{"name":"P"}"#).await;
        assert_eq!(created.status, StatusCode::CREATED);

        let resp = get(router, "/api/v1/projects/proj_000000").await;
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(resp.header("etag").as_deref(), Some("\"rev-0\""));
        assert_eq!(resp.json()["revision"], 0);
        assert_eq!(resp.json()["name"], "P");
    });
}

#[test]
fn unknown_project_returns_404_not_found() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let resp = get(router, "/api/v1/projects/proj_missing").await;
        assert_eq!(resp.status, StatusCode::NOT_FOUND);
        assert_eq!(resp.json()["error"]["code"], "NOT_FOUND");
    });
}

#[test]
fn create_rejects_unknown_fields_and_bad_names() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();

        let unknown = post(
            router.clone(),
            "/api/v1/projects",
            r#"{"name":"P","bogus":1}"#,
        )
        .await;
        assert_eq!(unknown.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(unknown.json()["error"]["code"], "SCHEMA_INVALID");

        let empty_name = post(router, "/api/v1/projects", r#"{"name":""}"#).await;
        assert_eq!(empty_name.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(empty_name.json()["error"]["code"], "SCHEMA_INVALID");
    });
}
