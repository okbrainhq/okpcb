//! Wiring SVG output contract (plan §7.4, §7.5).

use okpcb_contracts::asset_digest::compute_asset_digest;
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::empty_project;
use okpcb_projections::wiring::render_wiring_svg;
use serde_json::{Value, json};

fn finalize(mut asset: Value) -> Value {
    asset["digest"] = json!(compute_asset_digest(&asset).unwrap());
    asset
}

fn catalog() -> AssetCatalog {
    let fp = finalize(json!({
        "id": "fp", "version": 1, "name": "f", "origin": {"x_um": 0, "y_um": 0},
        "pads": [{
            "number": "1", "kind": "smd", "at": {"x_um": 0, "y_um": 0},
            "rotation_mdeg": 0, "shape": {"kind": "rect", "size": {"w_um": 1200, "h_um": 800}},
            "copper": {"mode": "surface", "layer": "*.Cu"},
            "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
            "mask_expansion_um": 0, "paste_expansion_um": 0,
            "layer_shape_overrides": [], "drill": null,
            "zone_connect": "inherit", "thermal": null
        }],
        "graphics": [], "courtyard": null
    }));
    let fp_digest = fp["digest"].as_str().unwrap().to_string();
    let pt = finalize(json!({
        "id": "pt", "version": 1, "name": "t", "manufacturer": null,
        "pins": [{"number": "1", "name": "1", "type": "passive"}],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1"]}],
        "package_variants": [{
            "id": "pkg", "name": null,
            "footprint": {"id": "fp", "version": 1, "digest": fp_digest},
            "pin_pad_map": [{"pin_number": "1", "pad_numbers": ["1"]}]
        }]
    }));
    let mut c = AssetCatalog::new();
    c.insert(AssetKind::Footprint, "fp", 1, fp);
    c.insert(AssetKind::PartType, "pt", 1, pt);
    c
}

#[test]
fn empty_circuit_is_exact_640x320() {
    let cat = catalog();
    let snap = empty_project::new("proj", "P");
    let svg = render_wiring_svg(&snap, &cat).expect("svg");
    let text = String::from_utf8(svg).expect("utf8");
    assert!(text.contains("viewBox=\"0 0 640 320\""), "{text}");
}

#[test]
fn empty_svg_has_exact_group_order() {
    let cat = catalog();
    let snap = empty_project::new("proj", "P");
    let svg = render_wiring_svg(&snap, &cat).expect("svg");
    let text = String::from_utf8(svg).expect("utf8");

    let background = text.find("layer-background").unwrap();
    let rails = text.find("layer-net-rails").unwrap();
    let wires = text.find("layer-wires").unwrap();
    let symbols = text.find("layer-symbols").unwrap();
    let markers = text.find("layer-markers").unwrap();
    let labels = text.find("layer-labels").unwrap();
    assert!(
        background < rails
            && rails < wires
            && wires < symbols
            && symbols < markers
            && markers < labels
    );
}

#[test]
fn output_ends_with_single_trailing_newline() {
    let cat = catalog();
    let snap = empty_project::new("proj", "P");
    let svg = render_wiring_svg(&snap, &cat).expect("svg");
    assert!(svg.ends_with(b"</svg>\n"));
    assert!(!svg.ends_with(b"</svg>\n\n"));
}
