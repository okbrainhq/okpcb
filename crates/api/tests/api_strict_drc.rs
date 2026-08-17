//! API strict-DRC endpoint test.

mod support;
use support::*;

use axum::http::StatusCode;

#[tokio::test]
async fn strict_drc_rejects_new_violation() {
    let (router, _repo) = test_app();
    let pid = create_routing_demo(router.clone()).await;

    // A 100 um trace with strict_drc = true must be rejected.
    let body = r#"{"op_id":"op_strict","author":"a","expected_revision":1,"strict_drc":true,
        "operations":[{"type":"add_trace","trace":{"id":"thin","net_id":"net_1","layer":"F.Cu","width_um":100,"start":{"x_um":10000,"y_um":60000},"path":[{"kind":"line","to":{"x_um":20000,"y_um":60000}}]}}]}"#;
    let resp = post(router.clone(), &format!("/api/v1/projects/{pid}/ops"), body).await;
    assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(resp.json()["error"]["code"], "SEMANTIC_INVALID");
    assert_eq!(resp.json()["error"]["path"], "/strict_drc");

    // The project revision is unchanged.
    let proj = get(router.clone(), &format!("/api/v1/projects/{pid}")).await;
    assert_eq!(proj.json()["revision"], 1);
}
