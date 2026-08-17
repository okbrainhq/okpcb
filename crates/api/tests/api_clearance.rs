//! API clearance endpoint test.

mod support;
use support::*;

use axum::http::StatusCode;

#[tokio::test]
async fn clearance_endpoint() {
    let (router, _repo) = test_app();
    let pid = create_routing_demo(router.clone()).await;
    let resp = get(
        router,
        &format!("/api/v1/projects/{pid}/clearance?point=20000,51000&layers=F.Cu&required_clearance_um=200"),
    )
    .await;
    assert_eq!(resp.status, StatusCode::OK);
    assert_eq!(resp.json()["legal"], true);
    assert_eq!(resp.json()["actual_clearance_um"], 900);
}
