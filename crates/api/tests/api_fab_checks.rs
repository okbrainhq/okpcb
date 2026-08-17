//! Fab checks section tests via GET /checks.

mod support;

use axum::http::StatusCode;
use support::{create_phase6_smoke, get, test_app};

#[test]
fn checks_reports_fab_pass_for_clean_board() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let pid = create_phase6_smoke(router.clone()).await;
        let checks = get(router, &format!("/api/v1/projects/{pid}/checks")).await;
        assert_eq!(checks.status, StatusCode::OK);
        let fab = &checks.json()["fab"];
        assert_eq!(fab["status"], "pass");
        assert_eq!(fab["errors"], serde_json::json!([]));
        assert_eq!(fab["dnp_parts"], serde_json::json!(["R3"]));
    });
}
