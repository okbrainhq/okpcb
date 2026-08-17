//! API connectivity endpoint test.

mod support;
use support::*;

use axum::http::StatusCode;

#[tokio::test]
async fn connectivity_endpoint_reports_complete() {
    let (router, _repo) = test_app();
    let pid = create_routing_demo(router.clone()).await;
    let conn = get(
        router,
        &format!("/api/v1/projects/{pid}/nets/net_1/connectivity"),
    )
    .await;
    assert_eq!(conn.status, StatusCode::OK);
    assert_eq!(conn.json()["complete"], true);
    assert_eq!(conn.json()["components"][0]["id"], "cc_0001");
}

#[tokio::test]
async fn unknown_net_is_404() {
    let (router, _repo) = test_app();
    let pid = create_routing_demo(router.clone()).await;
    let conn = get(
        router,
        &format!("/api/v1/projects/{pid}/nets/nope/connectivity"),
    )
    .await;
    assert_eq!(conn.status, StatusCode::NOT_FOUND);
}
