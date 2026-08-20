//! The assembled non-routing IMIX design: assets, circuit, placement, and the
//! ordered public-HTTP operation batches that reproduce it deterministically.
//!
//! Routing is deliberately absent; the returned batches stop after placement and
//! fabrication metadata. Inner planes are applied later by the finalize tool
//! once a human has routed the board.

use std::collections::BTreeMap;

use okpcb_contracts::wire::{
    AssetRef, CircuitPart, Net, NetClass, Operation, OperationEnvelope, PinRef, PointUm,
};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::empty_project::new;
use okpcb_core::reducer::reduce_batch;
use serde_json::Value;

use crate::assets::{build_footprints, build_part_types};
use crate::circuit::{NetSpec, PartSpec, net_specs, no_connect, part_specs};
use crate::placement::placement;

/// The frozen project name used by every replay.
pub const PROJECT_NAME: &str = "IMIX independent rebuild";

/// The frozen author for every committed envelope.
pub const AUTHOR: &str = "gen";

/// The complete non-routing design.
pub struct Design {
    pub footprints: Vec<Value>,
    pub part_types: Vec<Value>,
    pub catalog: AssetCatalog,
    pub parts: Vec<PartSpec>,
    pub nets: Vec<NetSpec>,
    /// part_id -> (x_um, y_um, rotation_mdeg, side)
    pub placement: BTreeMap<String, (i64, i64, i64, String)>,
}

/// Build the design and its exact immutable asset catalog.
pub fn build_design() -> Design {
    let footprints = build_footprints();
    let fp_map: BTreeMap<String, Value> = footprints
        .iter()
        .map(|f| (f["id"].as_str().unwrap().to_string(), f.clone()))
        .collect();
    let part_types = build_part_types(&fp_map);

    let mut catalog = AssetCatalog::new();
    for fp in &footprints {
        catalog.insert(AssetKind::Footprint, fp["id"].as_str().unwrap(), 1, fp.clone());
    }
    for pt in &part_types {
        catalog.insert(AssetKind::PartType, pt["id"].as_str().unwrap(), 1, pt.clone());
    }

    let placement = placement()
        .into_iter()
        .map(|(k, (x, y, r, s))| (k.to_string(), (x, y, r, s.to_string())))
        .collect();

    Design {
        footprints,
        part_types,
        catalog,
        parts: part_specs(),
        nets: net_specs(),
        placement,
    }
}

fn envelope(op_id: &str, expected_revision: u64, operations: Vec<Operation>) -> OperationEnvelope {
    OperationEnvelope {
        op_id: op_id.to_string(),
        author: AUTHOR.to_string(),
        expected_revision,
        strict_drc: false,
        operations,
    }
}

fn board_policy_ops() -> Vec<Operation> {
    vec![
        Operation::SetOutline {
            outline: okpcb_contracts::wire::BoardOutline {
                contours: vec![okpcb_contracts::wire::OutlineContour {
                    id: "outline".into(),
                    kind: "outer".into(),
                    start: PointUm { x_um: 0, y_um: 0 },
                    segments: vec![
                        okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: 30480, y_um: 0 } },
                        okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: 30480, y_um: 68580 } },
                        okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: 0, y_um: 68580 } },
                        okpcb_contracts::wire::LineOrArcSegment::Line { to: PointUm { x_um: 0, y_um: 0 } },
                    ],
                }],
            },
        },
        Operation::SetStackup {
            stackup: okpcb_contracts::wire::Stackup {
                board_thickness_um: 1600,
                layers: vec![
                    okpcb_contracts::wire::StackupLayer { name: "F.Cu".into(), kind: "copper".into(), thickness_um: 35 },
                    okpcb_contracts::wire::StackupLayer { name: "In1.Cu".into(), kind: "copper".into(), thickness_um: 35 },
                    okpcb_contracts::wire::StackupLayer { name: "In2.Cu".into(), kind: "copper".into(), thickness_um: 35 },
                    okpcb_contracts::wire::StackupLayer { name: "B.Cu".into(), kind: "copper".into(), thickness_um: 35 },
                ],
            },
        },
        Operation::SetRules {
            rules: okpcb_contracts::wire::RuleSet {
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
                    courtyard_clearance_um: 200,
                    component_to_edge_um: 200,
                },
            },
        },
        Operation::SetFabProfile { profile: "jlcpcb".into() },
        Operation::AddNetClass {
            net_class: NetClass {
                id: "audio".into(),
                track_width_um: 200,
                clearance_um: 200,
                via_diameter_um: 600,
                via_drill_um: 300,
                layer_preference: vec!["F.Cu".into(), "B.Cu".into()],
            },
        },
        Operation::AddNetClass {
            net_class: NetClass {
                id: "power".into(),
                track_width_um: 400,
                clearance_um: 200,
                via_diameter_um: 600,
                via_drill_um: 300,
                layer_preference: vec!["F.Cu".into(), "In1.Cu".into(), "In2.Cu".into(), "B.Cu".into()],
            },
        },
    ]
}

fn part_type_ref(design: &Design, pt_id: &str) -> AssetRef {
    let ptv = design
        .part_types
        .iter()
        .find(|p| p["id"].as_str() == Some(pt_id))
        .unwrap_or_else(|| panic!("unknown part type {pt_id}"));
    AssetRef {
        id: ptv["id"].as_str().unwrap().into(),
        version: 1,
        digest: ptv["digest"].as_str().unwrap().into(),
    }
}

/// The ordered, reviewable operation batches: `(batch_name, envelope)`.
///
/// Batches advance the revision 0 → 5:
///  1. `imix_board_policy_001`  — stackup, outline, rules, fab profile, net classes
///  2. `imix_circuit_parts_001` — the 58 parts
///  3. `imix_circuit_nets_001`  — the 32 nets + the INPUT1.5 no-connect
///  4. `imix_placement_001`     — the 58 placements (8 anchors + independent)
///  5. `imix_fab_parts_001`     — `set_fab_part` for every instance
pub fn batches(design: &Design) -> Vec<(String, OperationEnvelope)> {
    let mut out: Vec<(String, OperationEnvelope)> = Vec::new();
    let mut rev = 0u64;

    out.push(("imix_board_policy_001".to_string(), envelope("imix_board_policy_001", rev, board_policy_ops())));
    rev += 1;

    let mut parts_ops = Vec::new();
    for spec in &design.parts {
        parts_ops.push(Operation::AddPart {
            part: CircuitPart {
                id: spec.id.clone(),
                reference: spec.reference.clone(),
                value: spec.value.clone(),
                part_type: part_type_ref(design, &spec.part_type),
                package_variant_id: spec.variant.clone(),
            },
        });
    }
    out.push(("imix_circuit_parts_001".to_string(), envelope("imix_circuit_parts_001", rev, parts_ops)));
    rev += 1;

    let mut nets_ops = Vec::new();
    for net in &design.nets {
        nets_ops.push(Operation::AddNet {
            net: Net {
                id: net.id.clone(),
                name: net.name.clone(),
                net_class_id: net.class.clone(),
                pins: net
                    .pins
                    .iter()
                    .map(|(pid, pn)| PinRef { part_id: pid.clone(), pin_number: pn.clone() })
                    .collect(),
            },
        });
    }
    let (nc_part, nc_pin) = no_connect();
    nets_ops.push(Operation::SetNoConnect {
        pin: PinRef { part_id: nc_part, pin_number: nc_pin },
        present: true,
    });
    out.push(("imix_circuit_nets_001".to_string(), envelope("imix_circuit_nets_001", rev, nets_ops)));
    rev += 1;

    let mut place_ops = Vec::new();
    for spec in &design.parts {
        let (x, y, rot, side) = &design.placement[&spec.id];
        place_ops.push(Operation::PlacePart {
            part_id: spec.id.clone(),
            position: PointUm { x_um: *x, y_um: *y },
            rotation_mdeg: *rot,
            side: side.clone(),
        });
    }
    out.push(("imix_placement_001".to_string(), envelope("imix_placement_001", rev, place_ops)));
    rev += 1;

    let mut fab_ops = Vec::new();
    for spec in &design.parts {
        fab_ops.push(Operation::SetFabPart {
            fab_part: serde_json::json!({
                "part_id": spec.id,
                "lcsc_part": null,
                "dnp": false,
                "rotation_offset_mdeg": 0
            }),
        });
    }
    out.push(("imix_fab_parts_001".to_string(), envelope("imix_fab_parts_001", rev, fab_ops)));

    out
}

/// Apply every batch in-process, returning the final snapshot.
///
/// This is used only to *verify* the design and derive the frozen
/// `expected-semantics.json`; the replay harness reproduces the same state
/// strictly through the public HTTP routes.
pub fn reduce_in_process(design: &Design) -> okpcb_contracts::wire::ProjectSnapshot {
    let mut snap = new("proj_imix", PROJECT_NAME);
    for (_name, env) in batches(design) {
        snap = reduce_batch(&snap, &env, &design.catalog)
            .unwrap_or_else(|e| panic!("reduce batch {}: {e}", env.op_id))
            .snapshot;
    }
    snap
}
