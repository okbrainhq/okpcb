//! Shared test builders for the core Phase 3 tests.

#![allow(dead_code)]

pub mod phase5;

use okpcb_contracts::asset_digest::compute_asset_digest;
use okpcb_contracts::wire::{AssetRef, CircuitPart, Net, NetClass, PinRef, ProjectSnapshot};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::empty_project;
use serde_json::{Value, json};

/// Build a two-pad SMD footprint with a real digest.
pub fn footprint_two_pad() -> Value {
    let pad = |number: &str| {
        json!({
            "number": number, "kind": "smd",
            "at": {"x_um": 0, "y_um": 0}, "rotation_mdeg": 0,
            "shape": {"kind": "rect", "size": {"w_um": 1200, "h_um": 800}},
            "copper": {"mode": "surface", "layer": "*.Cu"},
            "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
            "mask_expansion_um": 0, "paste_expansion_um": 0,
            "layer_shape_overrides": [], "drill": null,
            "zone_connect": "inherit", "thermal": null
        })
    };
    finalize(json!({
        "id": "fp_two_pad", "version": 1, "name": "Two pad",
        "origin": {"x_um": 0, "y_um": 0},
        "pads": [pad("1"), pad("2")],
        "graphics": [], "courtyard": null
    }))
}

pub fn finalize(mut asset: Value) -> Value {
    let digest = compute_asset_digest(&asset).expect("digest");
    asset
        .as_object_mut()
        .unwrap()
        .insert("digest".into(), json!(digest));
    asset
}

pub fn fp_ref(fp: &Value) -> AssetRef {
    AssetRef {
        id: fp["id"].as_str().unwrap().to_string(),
        version: fp["version"].as_u64().unwrap(),
        digest: fp["digest"].as_str().unwrap().to_string(),
    }
}

/// A passive two-pin part type with pins `1` and `2` mapped to pads `1`/`2`.
pub fn part_type_passive() -> Value {
    let fp = footprint_two_pad();
    let ref_ = fp_ref(&fp);
    finalize(json!({
        "id": "pt_passive", "version": 1, "name": "Passive", "manufacturer": null,
        "pins": [
            {"number": "1", "name": "1", "type": "passive"},
            {"number": "2", "name": "2", "type": "passive"}
        ],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1", "2"]}],
        "package_variants": [{
            "id": "pkg", "name": null, "footprint": ref_,
            "pin_pad_map": [
                {"pin_number": "1", "pad_numbers": ["1"]},
                {"pin_number": "2", "pad_numbers": ["2"]}
            ]
        }]
    }))
}

/// A generic part type with given pins (number/name/type) and a full map.
pub fn part_type_custom(id: &str, pins: Value, map: Value) -> Value {
    let fp = footprint_two_pad();
    let ref_ = fp_ref(&fp);
    let units = pins
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["number"].as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    finalize(json!({
        "id": id, "version": 1, "name": id, "manufacturer": null,
        "pins": pins,
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": units}],
        "package_variants": [{
            "id": "pkg", "name": null, "footprint": ref_,
            "pin_pad_map": map
        }]
    }))
}

pub fn catalog_of(part_types: &[Value]) -> AssetCatalog {
    let mut catalog = AssetCatalog::new();
    for pt in part_types {
        catalog.insert(
            AssetKind::PartType,
            pt["id"].as_str().unwrap(),
            pt["version"].as_u64().unwrap(),
            pt.clone(),
        );
        // Insert the pinned footprint transitively.
        let fp = footprint_two_pad();
        let fp_id = fp["id"].as_str().unwrap().to_string();
        let fp_version = fp["version"].as_u64().unwrap();
        catalog.insert(AssetKind::Footprint, &fp_id, fp_version, fp);
    }
    catalog
}

pub fn part(id: &str, reference: &str, pt: &Value) -> CircuitPart {
    CircuitPart {
        id: id.to_string(),
        reference: reference.to_string(),
        value: "v".to_string(),
        part_type: AssetRef {
            id: pt["id"].as_str().unwrap().to_string(),
            version: pt["version"].as_u64().unwrap(),
            digest: pt["digest"].as_str().unwrap().to_string(),
        },
        package_variant_id: "pkg".to_string(),
    }
}

pub fn pin(part_id: &str, pin_number: &str) -> PinRef {
    PinRef {
        part_id: part_id.to_string(),
        pin_number: pin_number.to_string(),
    }
}

pub fn net(id: &str, name: &str, pins: Vec<PinRef>) -> Net {
    Net {
        id: id.to_string(),
        name: name.to_string(),
        net_class_id: "nc".to_string(),
        pins,
    }
}

pub fn net_class(id: &str) -> NetClass {
    NetClass {
        id: id.to_string(),
        track_width_um: 200,
        clearance_um: 200,
        via_diameter_um: 600,
        via_drill_um: 300,
        layer_preference: vec!["F.Cu".to_string(), "B.Cu".to_string()],
    }
}

pub fn base_snapshot() -> ProjectSnapshot {
    empty_project::new("proj_test", "Test")
}
