//! Export endpoint tests: media types, disposition, and byte content.

mod support;

use axum::http::{Method, StatusCode};
use support::{create_phase6_smoke, send, test_app};

#[test]
fn export_endpoints_return_bytes() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let (router, _repo) = test_app();
        let pid = create_phase6_smoke(router.clone()).await;

        let bom = send(
            router.clone(),
            Method::GET,
            &format!("/api/v1/projects/{pid}/export/bom.csv"),
            None,
        )
        .await;
        assert_eq!(bom.status, StatusCode::OK);
        assert_eq!(
            bom.header("content-type").unwrap(),
            "text/csv; charset=utf-8"
        );
        assert!(
            bom.header("content-disposition")
                .unwrap()
                .contains("-bom.csv")
        );
        assert!(bom.body.starts_with('\u{feff}'));
        assert!(bom.body.contains("R1, R2"));
        assert!(!bom.body.contains("R3"));

        let cpl = send(
            router.clone(),
            Method::GET,
            &format!("/api/v1/projects/{pid}/export/cpl.csv"),
            None,
        )
        .await;
        assert_eq!(cpl.status, StatusCode::OK);
        assert!(cpl.body.contains("Top"));
        assert!(cpl.body.contains("Bottom"));
        assert!(!cpl.body.contains("R3"));

        let gerber = send(
            router.clone(),
            Method::GET,
            &format!("/api/v1/projects/{pid}/export/gerber.zip"),
            None,
        )
        .await;
        assert_eq!(gerber.status, StatusCode::OK);
        assert_eq!(gerber.header("content-type").unwrap(), "application/zip");
        assert!(
            gerber
                .header("content-disposition")
                .unwrap()
                .contains("-gerber.zip")
        );
    });
}
