//! API ratsnest endpoint test.

mod support;
use support::*;

use axum::http::StatusCode;

#[tokio::test]
async fn ratsnest_endpoint() {
    let (router, _repo) = test_app();
    let pid = create_routing_demo(router.clone()).await;
    let rats = get(router, &format!("/api/v1/projects/{pid}/ratsnest")).await;
    assert_eq!(rats.status, StatusCode::OK);
    assert_eq!(rats.json()["project_id"], pid);
}
