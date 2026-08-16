//! Board read-model and board SVG API tests.

mod support;

use axum::http::StatusCode;
use okpcb_contracts::asset_digest::compute_asset_digest;
use serde_json::{Value, json};

use support::{get, post, test_app};

fn finalize(mut asset: Value) -> Value {
    let digest = compute_asset_digest(&asset).expect("digest");
    asset
        .as_object_mut()
        .unwrap()
        .insert("digest".into(), json!(digest));
    asset
}

fn footprint() -> Value {
    finalize(json!({
        "id": "fp_demo", "version": 1, "name": "Demo",
        "origin": {"x_um": 0, "y_um": 0},
        "pads": [{
            "number": "1", "kind": "smd",
            "at": {"x_um": 0, "y_um": 0}, "rotation_mdeg": 0,
            "shape": {"kind": "rect", "size": {"w_um": 1200, "h_um": 800}},
            "copper": {"mode": "surface", "layer": "*.Cu"},
            "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
            "mask_expansion_um": 0, "paste_expansion_um": 0,
            "layer_shape_overrides": [], "drill": null,
            "zone_connect": "inherit", "thermal": null
        }],
        "graphics": [],
        "courtyard": null
    }))
}

fn part_type(fp: &Value) -> Value {
    finalize(json!({
        "id": "pt_demo", "version": 1, "name": "Demo", "manufacturer": null,
        "pins": [{"number": "1", "name": "1", "type": "passive"}],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1"]}],
        "package_variants": [{
            "id": "pkg", "name": null,
            "footprint": {
                "id": fp["id"], "version": fp["version"], "digest": fp["digest"]
            },
            "pin_pad_map": [{"pin_number": "1", "pad_numbers": ["1"]}]
        }]
    }))
}

fn setup(rt: &tokio::runtime::Runtime, router: axum::Router) -> Value {
    let fp = footprint();
    let pt = part_type(&fp);
    rt.block_on(async {
        let fp_resp = post(router.clone(), "/api/v1/footprints", &fp.to_string()).await;
        assert_eq!(fp_resp.status, StatusCode::CREATED, "{:?}", fp_resp.body);

        let pt_resp = post(router.clone(), "/api/v1/part-types", &pt.to_string()).await;
        assert_eq!(pt_resp.status, StatusCode::CREATED, "{:?}", pt_resp.body);

        let proj = post(
            router.clone(),
            "/api/v1/projects",
            r#"{"name":"Phase 4 board"}"#,
        )
        .await;
        assert_eq!(proj.status, StatusCode::CREATED);
        proj.json()
    })
}

fn build_board_body(pt_digest: &str) -> String {
    json!({
        "op_id": "op_build", "author": "a", "expected_revision": 0, "strict_drc": false,
        "operations": [
            {"type": "add_part", "part": {
                "id": "part_u1", "reference": "U1", "value": "Demo",
                "part_type": {"id": "pt_demo", "version": 1, "digest": pt_digest},
                "package_variant_id": "pkg"
            }},
            {"type": "set_outline", "outline": {"contours": [{
                "id": "outer", "kind": "outer",
                "start": {"x_um": 0, "y_um": 0},
                "segments": [
                    {"kind": "line", "to": {"x_um": 40000, "y_um": 0}},
                    {"kind": "line", "to": {"x_um": 40000, "y_um": 30000}},
                    {"kind": "line", "to": {"x_um": 0, "y_um": 30000}},
                    {"kind": "line", "to": {"x_um": 0, "y_um": 0}}
                ]
            }]}},
            {"type": "set_stackup", "stackup": {
                "board_thickness_um": 1600,
                "layers": [
                    {"name": "F.Cu", "kind": "copper", "thickness_um": 35},
                    {"name": "B.Cu", "kind": "copper", "thickness_um": 35}
                ]
            }},
            {"type": "set_rules", "rules": {
                "copper": {"min_track_width_um":200,"min_clearance_um":200,"min_edge_clearance_um":250,"min_region_width_um":200},
                "vias": {"min_diameter_um":600,"min_drill_um":300,"min_annular_ring_um":150},
                "drills": {"min_pth_drill_um":300,"min_npth_drill_um":500,"min_slot_width_um":500,"min_hole_to_hole_um":250,"min_copper_to_hole_um":200,"min_hole_to_edge_um":300},
                "mask": {"min_sliver_um":100,"min_expansion_um":0},
                "silk": {"min_width_um":100,"min_clearance_to_mask_um":100},
                "placement": {"courtyard_clearance_um":200,"component_to_edge_um":250}
            }},
            {"type": "place_part", "part_id": "part_u1",
             "position": {"x_um": 20000, "y_um": 15000},
             "rotation_mdeg": 0, "side": "F"}
        ]
    })
    .to_string()
}

#[test]
fn board_endpoint_returns_read_model() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    let proj = setup(&rt, router.clone());
    let project_id = proj["id"].as_str().unwrap().to_string();
    let pt_digest = {
        let fp = footprint();
        let pt = part_type(&fp);
        pt["digest"].as_str().unwrap().to_string()
    };

    rt.block_on(async {
        let body = build_board_body(&pt_digest);
        let resp = post(
            router.clone(),
            &format!("/api/v1/projects/{project_id}/ops"),
            &body,
        )
        .await;
        assert_eq!(resp.status, StatusCode::OK, "{:?}", resp.body);

        let board = get(
            router.clone(),
            &format!("/api/v1/projects/{project_id}/board"),
        )
        .await;
        assert_eq!(board.status, StatusCode::OK);
        let v = board.json();
        assert_eq!(v["revision"], 1);
        assert_eq!(v["board"]["placements"][0]["part_id"], "part_u1");
        assert_eq!(v["board"]["placements"][0]["rotation_mdeg"], 0);
        assert_eq!(v["board"]["placements"][0]["side"], "F");
        assert_eq!(
            v["board"]["stackup"]["layers"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| l["name"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["F.Cu", "B.Cu"]
        );
    });
}

#[test]
fn board_svg_endpoint_returns_svg() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (router, _repo) = test_app();
    let proj = setup(&rt, router.clone());
    let project_id = proj["id"].as_str().unwrap().to_string();
    let pt_digest = {
        let fp = footprint();
        let pt = part_type(&fp);
        pt["digest"].as_str().unwrap().to_string()
    };

    rt.block_on(async {
        let body = build_board_body(&pt_digest);
        let resp = post(
            router.clone(),
            &format!("/api/v1/projects/{project_id}/ops"),
            &body,
        )
        .await;
        assert_eq!(resp.status, StatusCode::OK, "{:?}", resp.body);

        let svg = get(
            router,
            &format!("/api/v1/projects/{project_id}/render/board.svg"),
        )
        .await;
        assert_eq!(svg.status, StatusCode::OK);
        assert_eq!(svg.header("content-type").unwrap(), "image/svg+xml");
        assert!(svg.body.contains("<svg"));
        assert!(svg.body.contains("data-linear-unit=\"um\""));
    });
}
