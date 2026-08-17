//! Shared Phase 5 test builders: configured boards, footprints, part types,
//! and a deterministic asset catalog.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

use okpcb_contracts::asset_digest::compute_asset_digest;
use okpcb_contracts::wire::{
    AssetRef, BoardOutline, CircuitPart, Net, NetClass, Operation, OperationEnvelope, PinRef,
    ProjectSnapshot, RuleSet, Stackup,
};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::empty_project;
use okpcb_core::reducer::reduce_batch;
use serde_json::{Value, json};

/// A 200 um default rule set.
pub fn rules() -> RuleSet {
    RuleSet {
        copper: okpcb_contracts::wire::CopperRules {
            min_track_width_um: 200,
            min_clearance_um: 200,
            min_edge_clearance_um: 200,
            min_region_width_um: 200,
        },
        vias: okpcb_contracts::wire::ViaRules {
            min_diameter_um: 600,
            min_drill_um: 300,
            min_annular_ring_um: 150,
        },
        drills: okpcb_contracts::wire::DrillRules {
            min_pth_drill_um: 300,
            min_npth_drill_um: 300,
            min_slot_width_um: 500,
            min_hole_to_hole_um: 500,
            min_copper_to_hole_um: 200,
            min_hole_to_edge_um: 300,
        },
        mask: okpcb_contracts::wire::MaskRules {
            min_sliver_um: 100,
            min_expansion_um: 0,
        },
        silk: okpcb_contracts::wire::SilkRules {
            min_width_um: 100,
            min_clearance_to_mask_um: 100,
        },
        placement: okpcb_contracts::wire::PlacementRules {
            courtyard_clearance_um: 0,
            component_to_edge_um: 0,
        },
    }
}

pub fn four_layer_stackup() -> Stackup {
    Stackup {
        board_thickness_um: 1600,
        layers: ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
            .iter()
            .map(|n| okpcb_contracts::wire::StackupLayer {
                name: n.to_string(),
                kind: "copper".to_string(),
                thickness_um: 35,
            })
            .collect(),
    }
}

pub fn two_layer_stackup() -> Stackup {
    Stackup {
        board_thickness_um: 1600,
        layers: ["F.Cu", "B.Cu"]
            .iter()
            .map(|n| okpcb_contracts::wire::StackupLayer {
                name: n.to_string(),
                kind: "copper".to_string(),
                thickness_um: 35,
            })
            .collect(),
    }
}

pub fn outline_rect(w: i64, h: i64) -> BoardOutline {
    BoardOutline {
        contours: vec![okpcb_contracts::wire::OutlineContour {
            id: "outline".to_string(),
            kind: "outer".to_string(),
            start: okpcb_contracts::wire::PointUm { x_um: 0, y_um: 0 },
            segments: vec![
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: okpcb_contracts::wire::PointUm { x_um: w, y_um: 0 },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: okpcb_contracts::wire::PointUm { x_um: w, y_um: h },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: okpcb_contracts::wire::PointUm { x_um: 0, y_um: h },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: okpcb_contracts::wire::PointUm { x_um: 0, y_um: 0 },
                },
            ],
        }],
    }
}

/// A single-SMD-pad footprint with a circular pad at `(x, y)` of `diameter`.
pub fn circle_pad_footprint(id: &str, number: &str, x: i64, y: i64, diameter: i64) -> Value {
    finalize(json!({
        "id": id, "version": 1, "name": id,
        "origin": {"x_um": 0, "y_um": 0},
        "pads": [{
            "number": number, "kind": "smd",
            "at": {"x_um": x, "y_um": y}, "rotation_mdeg": 0,
            "shape": {"kind": "circle", "diameter_um": diameter},
            "copper": {"mode": "surface", "layer": "*.Cu"},
            "mask_layers": ["*.Mask"], "paste_layers": [],
            "mask_expansion_um": 0, "paste_expansion_um": 0,
            "layer_shape_overrides": [], "drill": null,
            "zone_connect": "solid", "thermal": null
        }],
        "graphics": [], "courtyard": null
    }))
}

/// A two-SMD-pad footprint with circular pads at given positions.
pub fn two_pad_footprint(id: &str, a: (i64, i64), b: (i64, i64)) -> Value {
    finalize(json!({
        "id": id, "version": 1, "name": id,
        "origin": {"x_um": 0, "y_um": 0},
        "pads": [
            smd_pad("1", a.0, a.1, 600),
            smd_pad("2", b.0, b.1, 600),
        ],
        "graphics": [], "courtyard": null
    }))
}

fn smd_pad(number: &str, x: i64, y: i64, diameter: i64) -> Value {
    json!({
        "number": number, "kind": "smd",
        "at": {"x_um": x, "y_um": y}, "rotation_mdeg": 0,
        "shape": {"kind": "circle", "diameter_um": diameter},
        "copper": {"mode": "surface", "layer": "*.Cu"},
        "mask_layers": ["*.Mask"], "paste_layers": [],
        "mask_expansion_um": 0, "paste_expansion_um": 0,
        "layer_shape_overrides": [], "drill": null,
        "zone_connect": "solid", "thermal": null
    })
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

/// A part type with pins `1..=n` mapping 1:1 to pads `1..=n`.
pub fn part_type_1to1(id: &str, fp: &Value, pin_count: usize) -> Value {
    let pins: Vec<Value> = (1..=pin_count)
        .map(|i| json!({"number": i.to_string(), "name": i.to_string(), "type": "passive"}))
        .collect();
    let map: Vec<Value> = (1..=pin_count)
        .map(|i| json!({"pin_number": i.to_string(), "pad_numbers": [i.to_string()]}))
        .collect();
    finalize(json!({
        "id": id, "version": 1, "name": id, "manufacturer": null,
        "pins": pins,
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": (1..=pin_count).map(|i| i.to_string()).collect::<Vec<_>>()}],
        "package_variants": [{
            "id": "pkg", "name": null, "footprint": fp_ref(fp),
            "pin_pad_map": map
        }]
    }))
}

/// Build a catalog from part types (inserting their footprints transitively).
pub fn catalog_with(part_types: &[Value], footprints: &[Value]) -> AssetCatalog {
    let mut catalog = AssetCatalog::new();
    for fp in footprints {
        let id = fp["id"].as_str().unwrap().to_string();
        let version = fp["version"].as_u64().unwrap();
        catalog.insert(AssetKind::Footprint, &id, version, fp.clone());
    }
    for pt in part_types {
        let id = pt["id"].as_str().unwrap().to_string();
        let version = pt["version"].as_u64().unwrap();
        catalog.insert(AssetKind::PartType, &id, version, pt.clone());
    }
    catalog
}

pub fn part(id: &str, reference: &str, pt_id: &str) -> CircuitPart {
    CircuitPart {
        id: id.to_string(),
        reference: reference.to_string(),
        value: "v".to_string(),
        part_type: AssetRef {
            id: pt_id.to_string(),
            version: 1,
            digest: String::new(), // filled by caller if needed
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

pub fn net_class() -> NetClass {
    NetClass {
        id: "nc".to_string(),
        track_width_um: 200,
        clearance_um: 200,
        via_diameter_um: 600,
        via_drill_um: 300,
        layer_preference: vec!["F.Cu".to_string(), "B.Cu".to_string()],
    }
}

fn envelope(revision: u64, ops: Vec<Operation>) -> OperationEnvelope {
    OperationEnvelope {
        op_id: "op".to_string(),
        author: "a".to_string(),
        expected_revision: revision,
        strict_drc: false,
        operations: ops,
    }
}

/// Build a configured board snapshot via operations (outline + stackup + rules).
pub fn configured_snapshot(project_id: &str) -> ProjectSnapshot {
    let mut snap = empty_project::new(project_id, "T");
    let mut rev = 0;
    for ops in [
        vec![Operation::SetOutline {
            outline: outline_rect(100_000, 100_000),
        }],
        vec![Operation::SetStackup {
            stackup: four_layer_stackup(),
        }],
        vec![Operation::SetRules { rules: rules() }],
    ] {
        let env = envelope(rev, ops);
        let reduced = reduce_batch(&snap, &env, &AssetCatalog::new()).expect("configure");
        snap = reduced.snapshot;
        rev = snap.revision;
    }
    snap
}

/// Place a part at (x, y) on the front side.
pub fn place(snap: &mut ProjectSnapshot, part_id: &str, x: i64, y: i64, assets: &AssetCatalog) {
    let rev = snap.revision;
    let env = envelope(
        rev,
        vec![Operation::PlacePart {
            part_id: part_id.to_string(),
            position: okpcb_contracts::wire::PointUm { x_um: x, y_um: y },
            rotation_mdeg: 0,
            side: "F".to_string(),
        }],
    );
    *snap = reduce_batch(snap, &env, assets).expect("place").snapshot;
}

/// Add a trace via an operation.
pub fn add_trace_op(
    snap: &mut ProjectSnapshot,
    id: &str,
    net_id: &str,
    layer: &str,
    width: i64,
    start: (i64, i64),
    pts: Vec<(i64, i64)>,
    assets: &AssetCatalog,
) {
    let path: Vec<Value> = pts
        .iter()
        .map(|(x, y)| json!({"kind": "line", "to": {"x_um": x, "y_um": y}}))
        .collect();
    let trace: okpcb_contracts::wire::Trace = serde_json::from_value(json!({
        "id": id, "net_id": net_id, "layer": layer, "width_um": width,
        "start": {"x_um": start.0, "y_um": start.1},
        "path": path
    }))
    .unwrap();
    let env = envelope(snap.revision, vec![Operation::AddTrace { trace }]);
    *snap = reduce_batch(snap, &env, assets)
        .expect("add trace")
        .snapshot;
}

/// Add a via via an operation.
pub fn add_via_op(
    snap: &mut ProjectSnapshot,
    id: &str,
    net_id: &str,
    x: i64,
    y: i64,
    diameter: i64,
    drill: i64,
    assets: &AssetCatalog,
) {
    let via: okpcb_contracts::wire::Via = serde_json::from_value(json!({
        "id": id, "net_id": net_id,
        "position": {"x_um": x, "y_um": y},
        "diameter_um": diameter, "drill_um": drill,
        "span": ["F.Cu", "B.Cu"]
    }))
    .unwrap();
    let env = envelope(snap.revision, vec![Operation::AddVia { via }]);
    *snap = reduce_batch(snap, &env, assets).expect("add via").snapshot;
}

/// Add a conductive region via an operation.
pub fn add_region_op(
    snap: &mut ProjectSnapshot,
    id: &str,
    net_id: &str,
    layer: &str,
    rings: Vec<Vec<(i64, i64)>>,
    assets: &AssetCatalog,
) {
    let region: okpcb_contracts::wire::ConductiveRegion = serde_json::from_value(json!({
        "id": id, "net_id": net_id, "layer": layer, "zone_intent_id": null,
        "rings": rings.iter().map(|r| r.iter().map(|(x,y)| json!({"x_um": x, "y_um": y})).collect::<Vec<_>>()).collect::<Vec<_>>()
    }))
    .unwrap();
    let env = envelope(snap.revision, vec![Operation::AddRegion { region }]);
    *snap = reduce_batch(snap, &env, assets)
        .expect("add region")
        .snapshot;
}

/// Build a routing demo: two single-pad parts (part_a, part_b) placed with a net
/// `net_1` connecting pin 1 of both. Returns (snapshot, catalog).
pub fn routing_demo() -> (ProjectSnapshot, AssetCatalog) {
    let fp = circle_pad_footprint("fp_one", "1", 0, 0, 600);
    let pt = part_type_1to1("pt_one", &fp, 1);
    let assets = catalog_with(std::slice::from_ref(&pt), std::slice::from_ref(&fp));

    let mut snap = configured_snapshot("proj_r");
    let pt_ref = AssetRef {
        id: pt["id"].as_str().unwrap().to_string(),
        version: pt["version"].as_u64().unwrap(),
        digest: pt["digest"].as_str().unwrap().to_string(),
    };

    // Add net class, parts, net.
    let ops = vec![
        Operation::AddNetClass {
            net_class: net_class(),
        },
        Operation::AddPart {
            part: CircuitPart {
                id: "part_a".to_string(),
                reference: "R1".to_string(),
                value: "v".to_string(),
                part_type: pt_ref.clone(),
                package_variant_id: "pkg".to_string(),
            },
        },
        Operation::AddPart {
            part: CircuitPart {
                id: "part_b".to_string(),
                reference: "R2".to_string(),
                value: "v".to_string(),
                part_type: pt_ref.clone(),
                package_variant_id: "pkg".to_string(),
            },
        },
        Operation::AddNet {
            net: net(
                "net_1",
                "NET_1",
                vec![pin("part_a", "1"), pin("part_b", "1")],
            ),
        },
    ];
    let env = envelope(snap.revision, ops);
    snap = reduce_batch(&snap, &env, &assets)
        .expect("circuit")
        .snapshot;

    place(&mut snap, "part_a", 10000, 50000, &assets);
    place(&mut snap, "part_b", 30000, 50000, &assets);
    (snap, assets)
}
