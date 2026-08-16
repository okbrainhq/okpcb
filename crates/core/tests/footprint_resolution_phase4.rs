//! Footprint geometry resolution tests (plan §5).

mod common;

use okpcb_contracts::wire::{Footprint, Placement};
use okpcb_core::footprint::resolver::resolve_footprint;
use okpcb_core::units::Point;
use serde_json::json;

fn fp(pads: serde_json::Value) -> Footprint {
    serde_json::from_value(json!({
        "id": "fp_test", "version": 1,
        "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        "name": "test", "origin": {"x_um": 0, "y_um": 0},
        "pads": pads,
        "graphics": [], "courtyard": null
    }))
    .expect("footprint")
}

fn placement(x: i64, y: i64, rotation: i64, side: &str) -> Placement {
    Placement {
        part_id: "part_u1".to_string(),
        position: okpcb_contracts::wire::PointUm { x_um: x, y_um: y },
        rotation_mdeg: rotation,
        side: side.to_string(),
    }
}

fn smd_pad(
    number: &str,
    at: (i64, i64),
    rotation: i64,
    shape: serde_json::Value,
) -> serde_json::Value {
    json!({
        "number": number, "kind": "smd",
        "at": {"x_um": at.0, "y_um": at.1}, "rotation_mdeg": rotation,
        "shape": shape,
        "copper": {"mode": "surface", "layer": "*.Cu"},
        "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [], "drill": null,
        "zone_connect": "inherit", "thermal": null
    })
}

#[test]
fn smd_front_cardinal_center() {
    let f = fp(json!([smd_pad(
        "1",
        (1000, 2000),
        0,
        json!({"kind": "rect", "size": {"w_um": 1200, "h_um": 800}})
    )]));
    let resolved = resolve_footprint(
        &f,
        "part_u1",
        &placement(10000, 20000, 0, "F"),
        &["F.Cu".to_string(), "B.Cu".to_string()],
    )
    .expect("resolve");
    assert_eq!(resolved.pads[0].center, Point::new(11000, 22000));
    assert_eq!(resolved.pads[0].copper[0].layer, "F.Cu");
    assert_eq!(resolved.pads[0].mask[0].layer, "F.Mask");
    assert_eq!(resolved.pads[0].paste[0].layer, "F.Paste");
}

#[test]
fn smd_back_cardinal_center() {
    // Verified vector: position (10000,20000), rotation 90000, side B,
    // pad at (1000,2000) -> world center (8000,19000).
    let f = fp(json!([smd_pad(
        "1",
        (1000, 2000),
        0,
        json!({"kind": "rect", "size": {"w_um": 1200, "h_um": 800}})
    )]));
    let resolved = resolve_footprint(
        &f,
        "part_u1",
        &placement(10000, 20000, 90000, "B"),
        &["F.Cu".to_string(), "B.Cu".to_string()],
    )
    .expect("resolve");
    assert_eq!(resolved.pads[0].center, Point::new(8000, 19000));
    assert_eq!(resolved.pads[0].copper[0].layer, "B.Cu");
}

#[test]
fn pth_span_expands_through_four_layers() {
    let f = fp(json!([{
        "number": "1", "kind": "pth",
        "at": {"x_um": 0, "y_um": 0}, "rotation_mdeg": 0,
        "shape": {"kind": "circle", "diameter_um": 600},
        "copper": {"mode": "span", "from_layer": "F.Cu", "to_layer": "B.Cu"},
        "mask_layers": ["*.Mask"], "paste_layers": [],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [], "drill": {"kind": "round", "diameter_um": 300, "offset": {"x_um": 0, "y_um": 0}},
        "zone_connect": "solid", "thermal": null
    }]));
    let stackup = ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let resolved =
        resolve_footprint(&f, "part_u1", &placement(0, 0, 0, "F"), &stackup).expect("resolve");
    let layers: Vec<String> = resolved.pads[0]
        .copper
        .iter()
        .map(|a| a.layer.clone())
        .collect();
    assert_eq!(layers, vec!["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]);
    assert!(resolved.pads[0].drill.as_ref().unwrap().plated);
}

#[test]
fn slot_back_orientation_verified_vector() {
    // Placement B/90000, pad angle 30000, drill angle 15000 -> slot angle 225000.
    let f = fp(json!([{
        "number": "1", "kind": "pth",
        "at": {"x_um": 0, "y_um": 0}, "rotation_mdeg": 30000,
        "shape": {"kind": "circle", "diameter_um": 1200},
        "copper": {"mode": "span", "from_layer": "F.Cu", "to_layer": "B.Cu"},
        "mask_layers": [], "paste_layers": [],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [],
        "drill": {"kind": "slot", "length_um": 1200, "width_um": 600, "rotation_mdeg": 15000, "offset": {"x_um": 0, "y_um": 0}},
        "zone_connect": "solid", "thermal": null
    }]));
    let stackup = ["F.Cu", "B.Cu"]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let resolved =
        resolve_footprint(&f, "part_u1", &placement(0, 0, 90000, "B"), &stackup).expect("resolve");
    let drill = resolved.pads[0].drill.as_ref().expect("drill");
    match &drill.kind {
        okpcb_core::footprint::resolved::ResolvedDrillKind::Slot { rotation_mdeg, .. } => {
            assert_eq!(*rotation_mdeg, 225000);
        }
        _ => panic!("expected slot"),
    }
}

#[test]
fn npth_is_not_conductive() {
    let f = fp(json!([{
        "number": "1", "kind": "npth",
        "at": {"x_um": 0, "y_um": 0}, "rotation_mdeg": 0,
        "shape": {"kind": "circle", "diameter_um": 1000},
        "copper": null,
        "mask_layers": ["*.Mask"], "paste_layers": [],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [], "drill": {"kind": "round", "diameter_um": 800, "offset": {"x_um": 0, "y_um": 0}},
        "zone_connect": "inherit", "thermal": null
    }]));
    let stackup = ["F.Cu", "B.Cu"]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let resolved =
        resolve_footprint(&f, "part_u1", &placement(0, 0, 0, "F"), &stackup).expect("resolve");
    assert!(resolved.pads[0].copper.is_empty());
    assert!(!resolved.pads[0].drill.as_ref().unwrap().plated);
}
