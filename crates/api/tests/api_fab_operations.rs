//! Fab operation API tests (set_fab_part / set_fab_profile).

mod support;

use axum::http::StatusCode;
use support::{create_phase6_smoke, get, post, test_app};

#[test]
fn set_fab_operations_persist_and_reflect_in_checks() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let pid = create_phase6_smoke(router.clone()).await;

        // The fab section reflects the DNP part and no missing LCSC.
        let checks = get(router.clone(), &format!("/api/v1/projects/{pid}/checks")).await;
        assert_eq!(checks.status, StatusCode::OK);
        let fab = &checks.json()["fab"];
        assert_eq!(fab["status"], "pass");
        assert_eq!(fab["dnp_parts"], serde_json::json!(["R3"]));
        assert_eq!(fab["missing_lcsc"], serde_json::json!([]));

        // set_fab_part with an unknown part id is rejected.
        let bad = r#"{"op_id":"op_bad_fab","author":"a","expected_revision":3,"strict_drc":false,"operations":[{"type":"set_fab_part","fab_part":{"part_id":"nope","lcsc_part":null,"dnp":false,"rotation_offset_mdeg":0}}]}"#;
        let resp = post(router, &format!("/api/v1/projects/{pid}/ops"), bad).await;
        assert_eq!(resp.status, StatusCode::UNPROCESSABLE_ENTITY);
    });
}
