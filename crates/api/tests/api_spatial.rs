//! API spatial endpoint test.

mod support;
use support::*;

use axum::http::StatusCode;

#[tokio::test]
async fn spatial_endpoint() {
    let (router, _repo) = test_app();
    let pid = create_routing_demo(router.clone()).await;
    let resp = get(
        router,
        &format!("/api/v1/projects/{pid}/spatial?bbox=0,0,40000,100000&layers=F.Cu&kinds=trace&include_geometry=true"),
    )
    .await;
    assert_eq!(resp.status, StatusCode::OK);
    assert_eq!(resp.json()["objects"][0]["kind"], "trace");
}

#[tokio::test]
async fn spatial_malformed_bbox_is_422() {
    let (router, _repo) = test_app();
    let pid = create_routing_demo(router.clone()).await;
    let resp = get(
        router,
        &format!("/api/v1/projects/{pid}/spatial?bbox=1,2,3&layers=F.Cu"),
    )
    .await;
    assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
}
