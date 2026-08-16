//! Circuit batch atomicity (plan §5, §10).

mod common;

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::wire::{Operation, OperationEnvelope, ProjectSnapshot};
use okpcb_core::reduce_error::ReduceError;
use okpcb_core::reducer::reduce_batch;

use common::{base_snapshot, catalog_of, net, net_class, part, part_type_passive, pin};

fn envelope(revision: u64, ops: Vec<Operation>) -> OperationEnvelope {
    OperationEnvelope {
        op_id: "op".to_string(),
        author: "agent:test".to_string(),
        expected_revision: revision,
        strict_drc: false,
        operations: ops,
    }
}

fn canonical(snap: &ProjectSnapshot) -> String {
    canonicalize(&serde_json::to_value(snap).expect("serialize")).expect("canonicalize")
}

#[test]
fn mixed_valid_invalid_batch_rolls_back_completely() {
    let base = base_snapshot();
    let before = canonical(&base);
    let pt = part_type_passive();
    let catalog = catalog_of(std::slice::from_ref(&pt));

    // Leading valid operations, then an invalid one (duplicate reference).
    let err = reduce_batch(
        &base,
        &envelope(
            0,
            vec![
                Operation::AddNetClass {
                    net_class: net_class("nc"),
                },
                Operation::AddPart {
                    part: part("p1", "U1", &pt),
                },
                Operation::AddPart {
                    part: part("p2", "U1", &pt), // duplicate reference
                },
                Operation::AddNet {
                    net: net("n1", "N1", vec![pin("p1", "1"), pin("p1", "2")]),
                },
            ],
        ),
        &catalog,
    )
    .unwrap_err();

    assert!(
        matches!(&err, ReduceError::Semantic { index: 2, .. }),
        "{err:?}"
    );
    // The base snapshot is untouched (the reducer mutates only a private clone).
    assert_eq!(canonical(&base), before);
    assert!(base.circuit.parts.is_empty());
    assert!(base.circuit.nets.is_empty());
    assert!(base.circuit.net_classes.is_empty());
}

#[test]
fn operations_execute_against_prior_items_in_same_batch() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let catalog = catalog_of(std::slice::from_ref(&pt));

    let reduced = reduce_batch(
        &base,
        &envelope(
            0,
            vec![
                Operation::AddNetClass {
                    net_class: net_class("nc"),
                },
                Operation::AddPart {
                    part: part("p1", "U1", &pt),
                },
                // This net references the part added by the prior item.
                Operation::AddNet {
                    net: net("n1", "N1", vec![pin("p1", "1"), pin("p1", "2")]),
                },
            ],
        ),
        &catalog,
    )
    .expect("reduce");

    assert_eq!(reduced.snapshot.circuit.parts.len(), 1);
    assert_eq!(reduced.snapshot.circuit.nets.len(), 1);
    assert_eq!(reduced.item_results.len(), 3);
}
