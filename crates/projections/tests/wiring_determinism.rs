//! Wiring SVG determinism and contract tests (plan §7).

use okpcb_contracts::asset_digest::compute_asset_digest;
use okpcb_contracts::wire::{Circuit, CircuitPart, Net, NetClass, PinRef, ProjectSnapshot};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::empty_project;
use okpcb_projections::wiring::render_wiring_svg;
use serde_json::{Value, json};

fn finalize(mut asset: Value) -> Value {
    let digest = compute_asset_digest(&asset).unwrap();
    asset["digest"] = json!(digest);
    asset
}

fn footprint() -> Value {
    let pad = |n: &str| {
        json!({
            "number": n, "kind": "smd", "at": {"x_um": 0, "y_um": 0},
            "rotation_mdeg": 0, "shape": {"kind": "rect", "size": {"w_um": 1200, "h_um": 800}},
            "copper": {"mode": "surface", "layer": "*.Cu"},
            "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
            "mask_expansion_um": 0, "paste_expansion_um": 0,
            "layer_shape_overrides": [], "drill": null,
            "zone_connect": "inherit", "thermal": null
        })
    };
    finalize(json!({
        "id": "fp", "version": 1, "name": "f", "origin": {"x_um": 0, "y_um": 0},
        "pads": [pad("1"), pad("2")], "graphics": [], "courtyard": null
    }))
}

fn part_type(pins: Value) -> Value {
    let fp = footprint();
    let map: Vec<Value> = pins
        .as_array()
        .unwrap()
        .iter()
        .map(|p| json!({"pin_number": p["number"], "pad_numbers": ["1"]}))
        .collect();
    let fp_ref = json!({"id": fp["id"], "version": fp["version"], "digest": fp["digest"]});
    finalize(json!({
        "id": "pt", "version": 1, "name": "t", "manufacturer": null,
        "pins": pins,
        "symbol_units": [{"id": "A", "name": null, "pin_numbers": pins.as_array().unwrap().iter().map(|p| p["number"].clone()).collect::<Vec<_>>()}],
        "package_variants": [{"id": "pkg", "name": null, "footprint": fp_ref, "pin_pad_map": map}]
    }))
}

fn catalog_with(part_types: &[Value]) -> AssetCatalog {
    let mut c = AssetCatalog::new();
    let fp = footprint();
    c.insert(AssetKind::Footprint, "fp", 1, fp);
    for pt in part_types {
        c.insert(AssetKind::PartType, "pt", 1, pt.clone());
    }
    c
}

fn part(id: &str, reference: &str) -> CircuitPart {
    let pt = part_type(json!([
        {"number": "1", "name": "A&B <test>", "type": "passive"},
        {"number": "2+", "name": "2+", "type": "passive"}
    ]));
    CircuitPart {
        id: id.to_string(),
        reference: reference.to_string(),
        value: "v".to_string(),
        part_type: okpcb_contracts::wire::AssetRef {
            id: "pt".to_string(),
            version: 1,
            digest: pt["digest"].as_str().unwrap().to_string(),
        },
        package_variant_id: "pkg".to_string(),
    }
}

fn snapshot(parts: Vec<CircuitPart>, nets: Vec<Net>, nc: Vec<PinRef>) -> ProjectSnapshot {
    let mut s = empty_project::new("proj", "P");
    s.circuit = Circuit {
        parts,
        nets,
        no_connects: nc,
        net_classes: vec![NetClass {
            id: "nc".to_string(),
            track_width_um: 200,
            clearance_um: 200,
            via_diameter_um: 600,
            via_drill_um: 300,
            layer_preference: vec!["F.Cu".to_string()],
        }],
    };
    s
}

fn pin(part_id: &str, n: &str) -> PinRef {
    PinRef {
        part_id: part_id.to_string(),
        pin_number: n.to_string(),
    }
}

#[test]
fn empty_circuit_is_exact_640x320() {
    let snap = empty_project::new("proj", "P");
    let cat = AssetCatalog::new();
    let svg = render_wiring_svg(&snap, &cat).expect("svg");
    let text = String::from_utf8(svg).expect("utf8");
    assert!(text.contains("viewBox=\"0 0 640 320\""), "{text}");
}

#[test]
fn rendering_is_deterministic() {
    let pt = part_type(json!([
        {"number": "1", "name": "A&B <test>", "type": "passive"},
        {"number": "2+", "name": "2+", "type": "passive"}
    ]));
    let cat = catalog_with(std::slice::from_ref(&pt));
    let p = part("p1", "R1");
    let snap = snapshot(
        vec![p.clone()],
        vec![Net {
            id: "n1".to_string(),
            name: "N1".to_string(),
            net_class_id: "nc".to_string(),
            pins: vec![pin("p1", "1"), pin("p1", "2+")],
        }],
        vec![],
    );

    let a = render_wiring_svg(&snap, &cat).expect("a");
    let b = render_wiring_svg(&snap, &cat).expect("b");
    assert_eq!(a, b);
}

#[test]
fn array_order_does_not_change_output() {
    let pt = part_type(json!([
        {"number": "1", "name": "1", "type": "passive"},
        {"number": "2", "name": "2", "type": "passive"}
    ]));
    let cat = catalog_with(std::slice::from_ref(&pt));

    // Same logical circuit with nets/no-connects in a different array order.
    let a = snapshot(
        vec![part("p1", "R1")],
        vec![Net {
            id: "n1".to_string(),
            name: "N1".to_string(),
            net_class_id: "nc".to_string(),
            pins: vec![pin("p1", "1"), pin("p1", "2")],
        }],
        vec![],
    );
    let b = snapshot(
        vec![part("p1", "R1")],
        vec![Net {
            id: "n1".to_string(),
            name: "N1".to_string(),
            net_class_id: "nc".to_string(),
            pins: vec![pin("p1", "2"), pin("p1", "1")],
        }],
        vec![],
    );
    assert_eq!(
        render_wiring_svg(&a, &cat).expect("a"),
        render_wiring_svg(&b, &cat).expect("b")
    );
}

#[test]
fn svg_ids_are_unique() {
    let pt = part_type(json!([
        {"number": "1", "name": "1", "type": "passive"},
        {"number": "2", "name": "2", "type": "passive"}
    ]));
    let cat = catalog_with(&[pt]);
    let snap = snapshot(
        vec![part("p1", "R1"), part("p2", "R2")],
        vec![Net {
            id: "n1".to_string(),
            name: "N1".to_string(),
            net_class_id: "nc".to_string(),
            pins: vec![pin("p1", "1"), pin("p2", "1")],
        }],
        vec![pin("p1", "2"), pin("p2", "2")],
    );
    let svg = render_wiring_svg(&snap, &cat).expect("svg");
    let text = String::from_utf8(svg).expect("utf8");

    let mut ids = std::collections::BTreeSet::new();
    for part in text.split("id=\"").skip(1) {
        let id = part.split('"').next().unwrap();
        assert!(ids.insert(id.to_string()), "duplicate id {id}");
    }
}

#[test]
fn xml_sensitive_text_is_escaped() {
    let pt = part_type(json!([
        {"number": "1", "name": "A&B <test>", "type": "passive"},
        {"number": "2+", "name": "2+", "type": "passive"}
    ]));
    let cat = catalog_with(&[pt]);
    let snap = snapshot(
        vec![part("p1", "R1")],
        vec![],
        vec![pin("p1", "1"), pin("p1", "2+")],
    );
    let svg = render_wiring_svg(&snap, &cat).expect("svg");
    let text = String::from_utf8(svg).expect("utf8");
    assert!(text.contains("A&amp;B &lt;test&gt;"), "{text}");
    assert!(text.contains("data-pin-number=\"2+\""));
}
