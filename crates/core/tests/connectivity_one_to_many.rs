//! One-to-many pin/pad mapping semantics.

mod common;

use okpcb_contracts::asset_digest::compute_asset_digest;
use okpcb_contracts::wire::{Operation, OperationEnvelope};
use okpcb_core::analysis::build::build_model;
use okpcb_core::connectivity::connectivity_response;
use okpcb_core::reducer::reduce_batch;
use serde_json::{Value, json};

use common::phase5::*;

fn footprint_two_pads() -> Value {
    let pad = |n: &str, x: i64| {
        json!({"number": n, "kind": "smd", "at": {"x_um": x, "y_um": 0}, "rotation_mdeg": 0,
            "shape": {"kind": "circle", "diameter_um": 600}, "copper": {"mode": "surface", "layer": "*.Cu"},
            "mask_layers": ["*.Mask"], "paste_layers": [], "mask_expansion_um": 0, "paste_expansion_um": 0,
            "layer_shape_overrides": [], "drill": null, "zone_connect": "solid", "thermal": null})
    };
    let mut fp = json!({"id": "fp_2p", "version": 1, "name": "fp_2p", "origin": {"x_um": 0, "y_um": 0},
        "pads": [pad("1", 0), pad("2", 5000)], "graphics": [], "courtyard": null});
    let d = compute_asset_digest(&fp).unwrap();
    fp.as_object_mut()
        .unwrap()
        .insert("digest".into(), json!(d));
    fp
}

fn part_type_1to_many(fp: &Value) -> Value {
    let mut pt = json!({"id": "pt_1m", "version": 1, "name": "pt_1m", "manufacturer": null,
        "pins": [{"number": "1", "name": "1", "type": "passive"}],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1"]}],
        "package_variants": [{"id": "pkg", "name": null,
            "footprint": {"id": "fp_2p", "version": 1, "digest": fp["digest"].as_str().unwrap()},
            "pin_pad_map": [{"pin_number": "1", "pad_numbers": ["1", "2"]}]}]});
    let d = compute_asset_digest(&pt).unwrap();
    pt.as_object_mut()
        .unwrap()
        .insert("digest".into(), json!(d));
    pt
}

#[test]
fn one_pin_many_pads_are_separate_nodes() {
    let fp = footprint_two_pads();
    let pt = part_type_1to_many(&fp);
    let assets = catalog_with(std::slice::from_ref(&pt), std::slice::from_ref(&fp));

    let mut snap = configured_snapshot("proj_1m");
    let pt_ref = okpcb_contracts::wire::AssetRef {
        id: "pt_1m".to_string(),
        version: 1,
        digest: pt["digest"].as_str().unwrap().to_string(),
    };
    let env = OperationEnvelope {
        op_id: "op".to_string(),
        author: "a".to_string(),
        expected_revision: snap.revision,
        strict_drc: false,
        operations: vec![
            Operation::AddNetClass {
                net_class: net_class(),
            },
            Operation::AddPart {
                part: okpcb_contracts::wire::CircuitPart {
                    id: "part_a".to_string(),
                    reference: "R1".to_string(),
                    value: "v".to_string(),
                    part_type: pt_ref,
                    package_variant_id: "pkg".to_string(),
                },
            },
            Operation::AddNet {
                net: net("net_1", "N", vec![pin("part_a", "1")]),
            },
        ],
    };
    snap = reduce_batch(&snap, &env, &assets).expect("setup").snapshot;
    place(&mut snap, "part_a", 0, 0, &assets);

    let model = build_model(&snap, &assets).expect("model");
    let resp = connectivity_response(&snap, &assets, &model, "net_1").expect("resp");
    // Two pads are separate components (mapping alone does not union them).
    assert!(!resp.complete);
    assert_eq!(resp.components.len(), 2);
    assert_eq!(resp.remaining_endpoints.len(), 1);
}
