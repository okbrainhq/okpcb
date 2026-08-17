//! Copper batch atomicity: a failing operation rolls back the whole batch.

mod common;
use common::phase5::*;

use okpcb_contracts::wire::{Operation, OperationEnvelope};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::reducer::reduce_batch;

#[test]
fn failing_copper_op_rolls_back_prior_ops_in_batch() {
    let fp = circle_pad_footprint("fp_one", "1", 0, 0, 600);
    let pt = part_type_1to1("pt_one", &fp, 1);
    let assets = catalog_with(std::slice::from_ref(&pt), std::slice::from_ref(&fp));
    let mut snap = configured_snapshot("proj_c");

    // Add a net so traces can reference it.
    let pt_ref = okpcb_contracts::wire::AssetRef {
        id: "pt_one".to_string(),
        version: 1,
        digest: pt["digest"].as_str().unwrap().to_string(),
    };
    let setup = vec![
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
    ];
    let env = OperationEnvelope {
        op_id: "op1".to_string(),
        author: "a".to_string(),
        expected_revision: snap.revision,
        strict_drc: false,
        operations: setup,
    };
    snap = reduce_batch(&snap, &env, &assets).expect("setup").snapshot;

    // A valid trace followed by an invalid trace (zero-length line).
    let good = Operation::AddTrace {
        trace: okpcb_contracts::wire::Trace {
            id: "t_good".to_string(),
            net_id: "net_1".to_string(),
            layer: "F.Cu".to_string(),
            width_um: 200,
            start: okpcb_contracts::wire::PointUm {
                x_um: 0,
                y_um: 1000,
            },
            path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
                to: okpcb_contracts::wire::PointUm {
                    x_um: 1000,
                    y_um: 1000,
                },
            }],
        },
    };
    let bad = Operation::AddTrace {
        trace: okpcb_contracts::wire::Trace {
            id: "t_bad".to_string(),
            net_id: "net_1".to_string(),
            layer: "F.Cu".to_string(),
            width_um: 200,
            start: okpcb_contracts::wire::PointUm {
                x_um: 0,
                y_um: 2000,
            },
            path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
                to: okpcb_contracts::wire::PointUm {
                    x_um: 0,
                    y_um: 2000,
                }, // zero length
            }],
        },
    };
    let env = OperationEnvelope {
        op_id: "op2".to_string(),
        author: "a".to_string(),
        expected_revision: snap.revision,
        strict_drc: false,
        operations: vec![good, bad],
    };
    let err = reduce_batch(&snap, &env, &assets).unwrap_err();
    assert!(matches!(
        err,
        okpcb_core::reduce_error::ReduceError::Semantic { .. }
    ));
    // Neither trace was added (whole batch rolled back).
    assert!(snap.board.copper.traces.is_empty());
    let _ = AssetCatalog::new();
}
