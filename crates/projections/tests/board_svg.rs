//! Board SVG projection tests (plan §9).

use okpcb_contracts::asset_digest::compute_asset_digest;
use okpcb_contracts::wire::{Operation, OperationEnvelope};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::empty_project;
use okpcb_core::reducer::reduce_batch;
use okpcb_projections::board::render_board_svg;
use serde_json::{Value, json};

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
        "courtyard": {"rings": [[
            {"x_um": -1000, "y_um": -1000},
            {"x_um": 1000, "y_um": -1000},
            {"x_um": 1000, "y_um": 1000},
            {"x_um": -1000, "y_um": 1000}
        ]]}
    }))
}

fn catalog() -> (Value, AssetCatalog) {
    let fp = footprint();
    let fp_id = fp["id"].as_str().unwrap().to_string();
    let fp_version = fp["version"].as_u64().unwrap();
    let digest = fp["digest"].as_str().unwrap().to_string();

    let pt = finalize(json!({
        "id": "pt_demo", "version": 1, "name": "Demo", "manufacturer": null,
        "pins": [{"number": "1", "name": "1", "type": "passive"}],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1"]}],
        "package_variants": [{
            "id": "pkg", "name": null,
            "footprint": {"id": fp_id, "version": fp_version, "digest": digest},
            "pin_pad_map": [{"pin_number": "1", "pad_numbers": ["1"]}]
        }]
    }));

    let mut c = AssetCatalog::new();
    c.insert(AssetKind::Footprint, &fp_id, fp_version, fp);
    c.insert(AssetKind::PartType, "pt_demo", 1, pt.clone());
    (pt, c)
}

fn envelope(rev: u64, ops: Vec<Operation>) -> OperationEnvelope {
    OperationEnvelope {
        op_id: "op_svg".to_string(),
        author: "agent:test".to_string(),
        expected_revision: rev,
        strict_drc: false,
        operations: ops,
    }
}

fn populated_snapshot() -> (okpcb_contracts::wire::ProjectSnapshot, AssetCatalog) {
    let (pt, catalog) = catalog();
    let pt_digest = pt["digest"].as_str().unwrap().to_string();
    let mut snap = empty_project::new("proj_svg", "SVG");

    let part: okpcb_contracts::wire::CircuitPart = serde_json::from_value(json!({
        "id": "part_u1", "reference": "U1", "value": "Demo",
        "part_type": {"id": "pt_demo", "version": 1, "digest": pt_digest},
        "package_variant_id": "pkg"
    }))
    .unwrap();

    snap = reduce_batch(
        &snap,
        &envelope(0, vec![Operation::AddPart { part }]),
        &catalog,
    )
    .expect("add part")
    .snapshot;

    let outline = serde_json::from_value(json!({
        "contours": [{
            "id": "outer", "kind": "outer",
            "start": {"x_um": 0, "y_um": 0},
            "segments": [
                {"kind": "line", "to": {"x_um": 40000, "y_um": 0}},
                {"kind": "line", "to": {"x_um": 40000, "y_um": 30000}},
                {"kind": "line", "to": {"x_um": 0, "y_um": 30000}},
                {"kind": "line", "to": {"x_um": 0, "y_um": 0}}
            ]
        }]
    }))
    .unwrap();
    let stackup = serde_json::from_value(json!({
        "board_thickness_um": 1600,
        "layers": [
            {"name": "F.Cu", "kind": "copper", "thickness_um": 35},
            {"name": "B.Cu", "kind": "copper", "thickness_um": 35}
        ]
    }))
    .unwrap();
    let rules = serde_json::from_value(json!({
        "copper": {"min_track_width_um":200,"min_clearance_um":200,"min_edge_clearance_um":250,"min_region_width_um":200},
        "vias": {"min_diameter_um":600,"min_drill_um":300,"min_annular_ring_um":150},
        "drills": {"min_pth_drill_um":300,"min_npth_drill_um":500,"min_slot_width_um":500,"min_hole_to_hole_um":250,"min_copper_to_hole_um":200,"min_hole_to_edge_um":300},
        "mask": {"min_sliver_um":100,"min_expansion_um":0},
        "silk": {"min_width_um":100,"min_clearance_to_mask_um":100},
        "placement": {"courtyard_clearance_um":200,"component_to_edge_um":250}
    }))
    .unwrap();

    snap = reduce_batch(
        &snap,
        &envelope(
            1,
            vec![
                Operation::SetOutline { outline },
                Operation::SetStackup { stackup },
                Operation::SetRules { rules },
                Operation::PlacePart {
                    part_id: "part_u1".to_string(),
                    position: okpcb_contracts::wire::PointUm {
                        x_um: 20000,
                        y_um: 15000,
                    },
                    rotation_mdeg: 0,
                    side: "F".to_string(),
                },
            ],
        ),
        &catalog,
    )
    .expect("configure")
    .snapshot;

    (snap, catalog)
}

#[test]
fn empty_board_renders_with_fallback_bounds() {
    let snap = empty_project::new("proj_empty", "Empty");
    let catalog = AssetCatalog::new();
    let bytes = render_board_svg(&snap, &catalog).expect("render");
    let text = std::str::from_utf8(&bytes).expect("utf8");
    assert!(text.contains("viewBox=\"-1000 -11000 12000 12000\""));
}

#[test]
fn populated_board_renders_with_unique_ids() {
    let (snap, catalog) = populated_snapshot();
    let bytes = render_board_svg(&snap, &catalog).expect("render");
    let text = std::str::from_utf8(&bytes).expect("utf8");
    let doc = roxmltree::Document::parse(text).expect("parse");
    let mut ids = std::collections::BTreeSet::new();
    for node in doc.descendants().filter(|n| n.is_element()) {
        if let Some(id) = node.attribute("id")
            && !ids.insert(id.to_string())
        {
            panic!("duplicate SVG id `{id}`");
        }
    }
    assert!(text.contains("data-linear-unit=\"um\""));
    assert!(text.contains("data-revision=\"2\""));
    assert!(text.contains("layer--"));
}

#[test]
fn output_ends_with_single_trailing_newline() {
    let (snap, catalog) = populated_snapshot();
    let bytes = render_board_svg(&snap, &catalog).expect("render");
    assert_eq!(bytes.last(), Some(&b'\n'));
    assert!(!bytes.ends_with(b"\n\n"));
}
