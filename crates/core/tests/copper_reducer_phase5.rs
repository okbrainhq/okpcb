//! Phase 5 copper reducer tests.

mod common;
use common::phase5::*;

use okpcb_contracts::wire::{Operation, OperationEnvelope};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::reducer::reduce_batch;

fn reduce(
    snap: &mut okpcb_contracts::wire::ProjectSnapshot,
    ops: Vec<Operation>,
    assets: &AssetCatalog,
) {
    let env = OperationEnvelope {
        op_id: "op".to_string(),
        author: "a".to_string(),
        expected_revision: snap.revision,
        strict_drc: false,
        operations: ops,
    };
    *snap = reduce_batch(snap, &env, assets).expect("reduce").snapshot;
}

#[test]
fn add_update_remove_trace_via_region_zone() {
    let fp = two_pad_footprint("fp_two", (0, 0), (3000, 0));
    let pt = part_type_1to1("pt_two", &fp, 2);
    let assets = catalog_with(std::slice::from_ref(&pt), std::slice::from_ref(&fp));
    let mut snap = configured_snapshot("proj_c");

    // Add a net so copper can reference it.
    let pt_ref = okpcb_contracts::wire::AssetRef {
        id: "pt_two".to_string(),
        version: 1,
        digest: pt["digest"].as_str().unwrap().to_string(),
    };
    reduce(
        &mut snap,
        vec![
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
        &assets,
    );

    add_trace_op(
        &mut snap,
        "t1",
        "net_1",
        "F.Cu",
        200,
        (1000, 1000),
        vec![(2000, 1000)],
        &assets,
    );
    add_via_op(&mut snap, "v1", "net_1", 5000, 5000, 600, 300, &assets);
    add_region_op(
        &mut snap,
        "r1",
        "net_1",
        "F.Cu",
        vec![vec![(0, 0), (10000, 0), (10000, 10000), (0, 10000)]],
        &assets,
    );

    assert!(snap.board.copper.traces.iter().any(|t| t.id == "t1"));
    assert!(snap.board.copper.vias.iter().any(|v| v.id == "v1"));
    assert!(snap.board.copper.regions.iter().any(|r| r.id == "r1"));

    // Duplicate id across collections is rejected.
    let dup = okpcb_contracts::wire::Trace {
        id: "t1".to_string(),
        net_id: "net_1".to_string(),
        layer: "F.Cu".to_string(),
        width_um: 200,
        start: okpcb_contracts::wire::PointUm { x_um: 0, y_um: 0 },
        path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
            to: okpcb_contracts::wire::PointUm {
                x_um: 1000,
                y_um: 0,
            },
        }],
    };
    let err = reduce_batch(
        &snap,
        &OperationEnvelope {
            op_id: "op2".to_string(),
            author: "a".to_string(),
            expected_revision: snap.revision,
            strict_drc: false,
            operations: vec![Operation::AddTrace { trace: dup }],
        },
        &assets,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        okpcb_core::reduce_error::ReduceError::Semantic { .. }
    ));

    // Remove works.
    reduce(
        &mut snap,
        vec![Operation::RemoveTrace {
            trace_id: "t1".to_string(),
        }],
        &assets,
    );
    assert!(!snap.board.copper.traces.iter().any(|t| t.id == "t1"));
}

#[test]
fn remove_net_fails_while_copper_references_it() {
    let fp = two_pad_footprint("fp_two", (0, 0), (3000, 0));
    let pt = part_type_1to1("pt_two", &fp, 2);
    let assets = catalog_with(std::slice::from_ref(&pt), std::slice::from_ref(&fp));
    let mut snap = configured_snapshot("proj_c");

    let pt_ref = okpcb_contracts::wire::AssetRef {
        id: "pt_two".to_string(),
        version: 1,
        digest: pt["digest"].as_str().unwrap().to_string(),
    };
    reduce(
        &mut snap,
        vec![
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
        &assets,
    );
    add_trace_op(
        &mut snap,
        "t1",
        "net_1",
        "F.Cu",
        200,
        (1000, 1000),
        vec![(2000, 1000)],
        &assets,
    );

    let err = reduce_batch(
        &snap,
        &OperationEnvelope {
            op_id: "op2".to_string(),
            author: "a".to_string(),
            expected_revision: snap.revision,
            strict_drc: false,
            operations: vec![Operation::RemoveNet {
                net_id: "net_1".to_string(),
            }],
        },
        &assets,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        okpcb_core::reduce_error::ReduceError::Semantic { .. }
    ));
}
