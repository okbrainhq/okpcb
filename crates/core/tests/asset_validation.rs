//! Asset semantic validation tests (plan §3.5).

mod common;

use okpcb_contracts::wire::{Footprint, PartType};
use okpcb_core::assets::validate::{validate_footprint, validate_part_type};
use serde_json::json;

use common::{catalog_of, footprint_two_pad, part_type_passive};

fn footprint(value: serde_json::Value) -> Footprint {
    serde_json::from_value(value).expect("footprint")
}

#[test]
fn valid_smd_pth_npth_inventory_passes() {
    let fp = footprint_two_pad();
    assert!(validate_footprint(&footprint(fp)).is_ok());
}

#[test]
fn duplicate_pad_numbers_reject() {
    let mut fp = footprint_two_pad();
    fp["pads"][1]["number"] = json!("1");
    let err = validate_footprint(&footprint(fp)).unwrap_err();
    assert!(err.path.contains("/pads/1/number"), "{}", err.path);
}

#[test]
fn slot_length_must_meet_width() {
    let mut fp = footprint_two_pad();
    // Convert pad 2 to NPTH with a too-short slot.
    fp["pads"][1] = json!({
        "number": "2", "kind": "npth",
        "at": {"x_um": 0, "y_um": 0}, "rotation_mdeg": 0,
        "shape": {"kind": "circle", "diameter_um": 1000},
        "copper": null, "mask_layers": [], "paste_layers": [],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [],
        "drill": {"kind": "slot", "length_um": 500, "width_um": 800, "rotation_mdeg": 0, "offset": {"x_um": 0, "y_um": 0}},
        "zone_connect": "inherit", "thermal": null
    });
    let err = validate_footprint(&footprint(fp)).unwrap_err();
    assert!(err.path.contains("/drill"), "{}", err.path);
}

#[test]
fn thermal_requires_thermal_zone_connect() {
    let mut fp = footprint_two_pad();
    fp["pads"][0]["thermal"] = json!({
        "spoke_count": 4, "spoke_width_um": 200, "gap_um": 200, "angle_offset_mdeg": 45000
    });
    // zone_connect is still "inherit" but thermal is non-null.
    let err = validate_footprint(&footprint(fp)).unwrap_err();
    assert!(err.path.contains("/thermal"), "{}", err.path);
}

#[test]
fn duplicate_pin_numbers_reject() {
    let pt_value = part_type_passive();
    let mut pt: PartType = serde_json::from_value(pt_value).expect("part type");
    pt.pins[1].number = "1".to_string();
    let catalog = catalog_of(&[]);
    let err = validate_part_type(&pt, &catalog).unwrap_err();
    assert!(err.path.contains("/pins/1/number"), "{}", err.path);
}

#[test]
fn pin_in_multiple_units_rejects() {
    let mut pt: PartType = serde_json::from_value(part_type_passive()).expect("part type");
    // Put pin 1 into two units.
    pt.symbol_units.push(okpcb_contracts::wire::SymbolUnit {
        id: "u2".to_string(),
        name: None,
        pin_numbers: vec!["1".to_string()],
    });
    let catalog = catalog_of(&[]);
    let err = validate_part_type(&pt, &catalog).unwrap_err();
    assert!(err.path.contains("/symbol_units"), "{}", err.path);
}

#[test]
fn pad_mapped_twice_rejects() {
    let mut pt: PartType = serde_json::from_value(part_type_passive()).expect("part type");
    pt.package_variants[0].pin_pad_map[1].pad_numbers = vec!["1".to_string()];
    // A catalog that contains the pinned footprint (transitively).
    let catalog = catalog_of(&[part_type_passive()]);
    let err = validate_part_type(&pt, &catalog).unwrap_err();
    assert!(err.path.contains("/pin_pad_map"), "{}", err.path);
}

#[test]
fn missing_footprint_rejects() {
    let mut pt: PartType = serde_json::from_value(part_type_passive()).expect("part type");
    pt.package_variants[0].footprint.digest = format!("sha256:{}", "0".repeat(64));
    // Empty catalog: footprint won't resolve.
    let catalog = catalog_of(&[]);
    let err = validate_part_type(&pt, &catalog).unwrap_err();
    assert!(err.path.contains("/footprint"), "{}", err.path);
}

#[test]
fn non_conductive_pad_cannot_map() {
    // Build an NPTH footprint and a part type mapping its mechanical pad.
    let fp_npth = common::finalize(json!({
        "id": "fp_npth", "version": 1, "name": "x",
        "origin": {"x_um": 0, "y_um": 0},
        "pads": [{
            "number": "MH1", "kind": "npth",
            "at": {"x_um": 0, "y_um": 0}, "rotation_mdeg": 0,
            "shape": {"kind": "circle", "diameter_um": 1000},
            "copper": null, "mask_layers": [], "paste_layers": [],
            "mask_expansion_um": 0, "paste_expansion_um": 0,
            "layer_shape_overrides": [],
            "drill": {"kind": "round", "diameter_um": 800, "offset": {"x_um": 0, "y_um": 0}},
            "zone_connect": "inherit", "thermal": null
        }],
        "graphics": [], "courtyard": null
    }));
    let digest = fp_npth["digest"].as_str().unwrap().to_string();

    let pt_value = common::finalize(json!({
        "id": "pt_npth", "version": 1, "name": "x", "manufacturer": null,
        "pins": [{"number": "1", "name": "1", "type": "passive"}],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1"]}],
        "package_variants": [{
            "id": "pkg", "name": null,
            "footprint": {"id": "fp_npth", "version": 1, "digest": digest},
            "pin_pad_map": [{"pin_number": "1", "pad_numbers": ["MH1"]}]
        }]
    }));
    let mut catalog = okpcb_core::assets::catalog::AssetCatalog::new();
    catalog.insert(
        okpcb_core::assets::catalog::AssetKind::Footprint,
        "fp_npth",
        1,
        fp_npth,
    );
    let pt: PartType = serde_json::from_value(pt_value).expect("part type");
    let err = validate_part_type(&pt, &catalog).unwrap_err();
    assert!(err.path.contains("/pad_numbers"), "{}", err.path);
}

#[test]
fn partial_binding_is_allowed() {
    // A part type with pin 1 mapped but pin 2 unmapped stores successfully.
    let fp = footprint_two_pad();
    let fp_digest = fp["digest"].as_str().unwrap().to_string();
    let pt_value = common::finalize(json!({
        "id": "pt_partial", "version": 1, "name": "x", "manufacturer": null,
        "pins": [
            {"number": "1", "name": "1", "type": "passive"},
            {"number": "2", "name": "2", "type": "passive"}
        ],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1", "2"]}],
        "package_variants": [{
            "id": "pkg", "name": null,
            "footprint": {"id": "fp_two_pad", "version": 1, "digest": fp_digest},
            "pin_pad_map": [{"pin_number": "1", "pad_numbers": ["1"]}]
        }]
    }));
    let mut catalog = okpcb_core::assets::catalog::AssetCatalog::new();
    catalog.insert(
        okpcb_core::assets::catalog::AssetKind::Footprint,
        "fp_two_pad",
        1,
        fp,
    );
    let pt: PartType = serde_json::from_value(pt_value).expect("part type");
    assert!(validate_part_type(&pt, &catalog).is_ok());
}
