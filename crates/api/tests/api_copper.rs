//! API copper and routing endpoint tests.

mod support;
use support::*;

use axum::http::StatusCode;

#[tokio::test]
async fn copper_and_connectivity_endpoints() {
    let (router, _repo) = test_app();
    let pid = create_routing_demo(router.clone()).await;

    // /copper
    let copper = get(router.clone(), &format!("/api/v1/projects/{pid}/copper")).await;
    assert_eq!(copper.status, StatusCode::OK);
    assert_eq!(copper.json()["copper"]["traces"][0]["id"], "trace_1");

    // /nets/:netId/connectivity
    let conn = get(
        router.clone(),
        &format!("/api/v1/projects/{pid}/nets/net_1/connectivity"),
    )
    .await;
    assert_eq!(conn.status, StatusCode::OK);
    assert_eq!(conn.json()["complete"], true);

    // /ratsnest (complete net -> no airwires)
    let rats = get(router.clone(), &format!("/api/v1/projects/{pid}/ratsnest")).await;
    assert_eq!(rats.status, StatusCode::OK);
    assert_eq!(rats.json()["airwires"].as_array().unwrap().len(), 0);

    // /spatial
    let spatial = get(
        router.clone(),
        &format!("/api/v1/projects/{pid}/spatial?bbox=0,0,40000,100000&layers=F.Cu&kinds=trace&include_geometry=true"),
    )
    .await;
    assert_eq!(spatial.status, StatusCode::OK);
    let objects = spatial.json()["objects"].as_array().unwrap().clone();
    assert!(
        objects.iter().any(|o| o["object_ref"] == "trace_1"),
        "{objects:?}"
    );

    // /clearance
    let clearance = get(
        router.clone(),
        &format!("/api/v1/projects/{pid}/clearance?point=20000,51000&layers=F.Cu&required_clearance_um=200"),
    )
    .await;
    assert_eq!(clearance.status, StatusCode::OK);
    assert_eq!(clearance.json()["legal"], true);

    // /copper/candidates/check
    let cand = post(
        router.clone(),
        &format!("/api/v1/projects/{pid}/copper/candidates/check"),
        r#"{"candidates":[{"id":"cand_1","net_id":"net_1","layer":"F.Cu","width_um":200,"start":{"x_um":10000,"y_um":60000},"path":[{"kind":"line","to":{"x_um":30000,"y_um":60000}}]}],"ignore_objects":[],"strict_rules":true}"#,
    )
    .await;
    assert_eq!(cand.status, StatusCode::OK, "{cand:?}");
    assert_eq!(cand.json()["legal"], true);
}
