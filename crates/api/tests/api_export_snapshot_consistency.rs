//! Export determinism: repeated requests at one revision are byte-identical.

mod support;

use axum::http::Method;
use support::{create_phase6_smoke, send, test_app};

#[test]
fn repeated_exports_are_byte_identical() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let pid = create_phase6_smoke(router.clone()).await;

        for suffix in ["bom.csv", "cpl.csv", "gerber.zip"] {
            let uri = format!("/api/v1/projects/{pid}/export/{suffix}");
            let a = send(router.clone(), Method::GET, &uri, None).await;
            let b = send(router.clone(), Method::GET, &uri, None).await;
            assert_eq!(a.body, b.body, "export `{suffix}` must be deterministic");
            assert_eq!(a.status, b.status);
        }
    });
}
