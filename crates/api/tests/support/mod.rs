//! Shared test support for the API crate: boot the real router against an
//! in-memory repository and drive it with `tower::ServiceExt::oneshot`.

#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use okpcb_api::app;
use okpcb_api::state::AppState;
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::validators::Validators;
use okpcb_persistence::{ProjectIdGenerator, Repository};

/// Deterministic project IDs.
pub struct FixedIds(pub AtomicU64);

impl ProjectIdGenerator for FixedIds {
    fn generate(&self) -> String {
        let n = self.0.fetch_add(1, Ordering::SeqCst);
        format!("proj_{n:06}")
    }
}

pub fn validators() -> Arc<Validators> {
    let catalog = Catalog::load().expect("catalog");
    Arc::new(Validators::load(&catalog).expect("validators"))
}

pub fn test_app() -> (Router, Arc<Repository>) {
    let validators = validators();
    let repo = Arc::new(
        Repository::open_in_memory(validators.clone())
            .expect("open")
            .with_id_generator(FixedIds(AtomicU64::new(0))),
    );
    let state = AppState::new(repo.clone(), validators);
    (app(state), repo)
}

#[derive(Debug)]
pub struct Response {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl Response {
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).expect("response is JSON")
    }

    pub fn header(&self, name: &str) -> Option<String> {
        self.headers
            .get(name)
            .map(|v| v.to_str().expect("ascii header").to_string())
    }
}

pub async fn send(router: Router, method: Method, uri: &str, body: Option<&str>) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    let request = builder
        .body(Body::from(body.unwrap_or_default().to_string()))
        .expect("valid request");

    let response = router.oneshot(request).await.expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    Response {
        status,
        headers,
        body: String::from_utf8_lossy(&bytes).to_string(),
    }
}

pub async fn get(router: Router, uri: &str) -> Response {
    send(router, Method::GET, uri, None).await
}

pub async fn post(router: Router, uri: &str, body: &str) -> Response {
    send(router, Method::POST, uri, Some(body)).await
}

pub async fn delete(router: Router, uri: &str) -> Response {
    send(router, Method::DELETE, uri, None).await
}

/// Build a routing demo via the HTTP API: two single-pad parts, a net, board
/// config, and a bridging trace. Returns the project id.
pub async fn create_routing_demo(router: Router) -> String {
    let fp = include_str!("../data/phase5/footprint-routing-demo-v1.json");
    let pt = include_str!("../data/phase5/part-type-routing-demo-v1.json");
    let fp_resp = post(router.clone(), "/api/v1/footprints", fp).await;
    assert_eq!(fp_resp.status, StatusCode::CREATED, "{fp_resp:?}");
    let pt_resp = post(router.clone(), "/api/v1/part-types", pt).await;
    assert_eq!(pt_resp.status, StatusCode::CREATED, "{pt_resp:?}");

    let proj_resp = post(
        router.clone(),
        "/api/v1/projects",
        r#"{"name":"routing demo"}"#,
    )
    .await;
    assert_eq!(proj_resp.status, StatusCode::CREATED);
    let pid = proj_resp.json()["id"].as_str().unwrap().to_string();

    let pt_digest = "sha256:00326188d12f241474972d1a0fb3c974906fdf998a896024de57bd25d62084c5";
    let fp_digest = "sha256:9ee6e9ff86628923d6fa41ee73e7476aec35d1089521413e553adb25999f81bf";

    // Setup ops (revision 0 -> 1).
    let setup = serde_json::json!({
        "op_id": "op_setup", "author": "a", "expected_revision": 0, "strict_drc": false,
        "operations": [
            {"type":"set_outline","outline":{"contours":[{"id":"outline","kind":"outer","start":{"x_um":0,"y_um":0},
              "segments":[{"kind":"line","to":{"x_um":100000,"y_um":0}},{"kind":"line","to":{"x_um":100000,"y_um":100000}},{"kind":"line","to":{"x_um":0,"y_um":100000}},{"kind":"line","to":{"x_um":0,"y_um":0}}]}]}},
            {"type":"set_stackup","stackup":{"board_thickness_um":1600,"layers":[{"name":"F.Cu","kind":"copper","thickness_um":35},{"name":"B.Cu","kind":"copper","thickness_um":35}]}},
            {"type":"set_rules","rules":{"copper":{"min_track_width_um":200,"min_clearance_um":200,"min_edge_clearance_um":200,"min_region_width_um":200},
              "vias":{"min_diameter_um":600,"min_drill_um":300,"min_annular_ring_um":150},
              "drills":{"min_pth_drill_um":300,"min_npth_drill_um":300,"min_slot_width_um":500,"min_hole_to_hole_um":500,"min_copper_to_hole_um":200,"min_hole_to_edge_um":300},
              "mask":{"min_sliver_um":100,"min_expansion_um":0},
              "silk":{"min_width_um":100,"min_clearance_to_mask_um":100},
              "placement":{"courtyard_clearance_um":0,"component_to_edge_um":0}}},
            {"type":"add_net_class","net_class":{"id":"nc","track_width_um":200,"clearance_um":200,"via_diameter_um":600,"via_drill_um":300,"layer_preference":["F.Cu","B.Cu"]}},
            {"type":"add_part","part":{"id":"part_a","reference":"R1","value":"v","part_type":{"id":"pt_routing_demo","version":1,"digest":pt_digest},"package_variant_id":"pkg"}},
            {"type":"add_part","part":{"id":"part_b","reference":"R2","value":"v","part_type":{"id":"pt_routing_demo","version":1,"digest":pt_digest},"package_variant_id":"pkg"}},
            {"type":"add_net","net":{"id":"net_1","name":"NET_1","net_class_id":"nc","pins":[{"part_id":"part_a","pin_number":"1"},{"part_id":"part_b","pin_number":"1"}]}},
            {"type":"place_part","part_id":"part_a","position":{"x_um":10000,"y_um":50000},"rotation_mdeg":0,"side":"F"},
            {"type":"place_part","part_id":"part_b","position":{"x_um":30000,"y_um":50000},"rotation_mdeg":0,"side":"F"},
            {"type":"add_trace","trace":{"id":"trace_1","net_id":"net_1","layer":"F.Cu","width_um":200,"start":{"x_um":10000,"y_um":50000},"path":[{"kind":"line","to":{"x_um":30000,"y_um":50000}}]}}
        ]
    });
    let resp = post(
        router.clone(),
        &format!("/api/v1/projects/{pid}/ops"),
        &setup.to_string(),
    )
    .await;
    assert_eq!(resp.status, StatusCode::OK, "{resp:?}");
    let _ = fp_digest;
    pid
}

/// Build the Phase 6 smoke board via the HTTP API (footprint/part-type/project
/// plus circuit/board/routing/fab operations). Returns the project id.
pub async fn create_phase6_smoke(router: Router) -> String {
    let fp = include_str!("../data/phase6/footprint-assembly-demo-v1.json");
    let pt = include_str!("../data/phase6/part-type-assembly-demo-v1.json");
    let setup = include_str!("../data/phase6/smoke-circuit-board-ops.json");
    let routing = include_str!("../data/phase6/smoke-routing-region-ops.json");
    let fab = include_str!("../data/phase6/smoke-fab-ops.json");

    let fp_resp = post(router.clone(), "/api/v1/footprints", fp).await;
    assert_eq!(fp_resp.status, StatusCode::CREATED, "{fp_resp:?}");
    let pt_resp = post(router.clone(), "/api/v1/part-types", pt).await;
    assert_eq!(pt_resp.status, StatusCode::CREATED, "{pt_resp:?}");

    let proj_resp = post(
        router.clone(),
        "/api/v1/projects",
        r#"{"name":"phase6-smoke"}"#,
    )
    .await;
    assert_eq!(proj_resp.status, StatusCode::CREATED);
    let pid = proj_resp.json()["id"].as_str().unwrap().to_string();

    for body in [setup, routing, fab] {
        let resp = post(router.clone(), &format!("/api/v1/projects/{pid}/ops"), body).await;
        assert_eq!(resp.status, StatusCode::OK, "{resp:?}");
    }
    pid
}
