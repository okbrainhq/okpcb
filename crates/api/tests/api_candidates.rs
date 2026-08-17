//! API candidate check endpoint test.

mod support;
use support::*;

use axum::http::StatusCode;

#[tokio::test]
async fn candidate_check_endpoint() {
    let (router, _repo) = test_app();
    let pid = create_routing_demo(router.clone()).await;
    let resp = post(
        router.clone(),
        &format!("/api/v1/projects/{pid}/copper/candidates/check"),
        r#"{"candidates":[{"id":"cand_1","net_id":"net_1","layer":"F.Cu","width_um":200,"start":{"x_um":10000,"y_um":60000},"path":[{"kind":"line","to":{"x_um":30000,"y_um":60000}}]}],"ignore_objects":[],"strict_rules":true}"#,
    )
    .await;
    assert_eq!(resp.status, StatusCode::OK, "{resp:?}");
    assert_eq!(resp.json()["legal"], true);

    // Candidate did not persist.
    let proj = get(router, &format!("/api/v1/projects/{pid}")).await;
    assert_eq!(proj.json()["revision"], 1);
}
