//! Reducer determinism (plan §7.1, §4.5).
//!
//! Repeated reduction must yield byte-identical canonical snapshots and item
//! results, and serialization must be stable across round-trips.

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::wire::{Operation, OperationEnvelope, ProjectSnapshot};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::empty_project;
use okpcb_core::reducer::reduce_batch;

fn rename(name: &str) -> Operation {
    Operation::SetProjectName {
        name: name.to_string(),
    }
}

fn envelope(revision: u64, ops: Vec<Operation>) -> OperationEnvelope {
    OperationEnvelope {
        op_id: "op_det".to_string(),
        author: "agent:det".to_string(),
        expected_revision: revision,
        strict_drc: true,
        operations: ops,
    }
}

fn canonical(snap: &ProjectSnapshot) -> String {
    canonicalize(&serde_json::to_value(snap).expect("serialize")).expect("canonicalize")
}

#[test]
fn repeated_reduction_is_byte_identical() {
    let base = empty_project::new("proj_det", "Start");
    let env = envelope(0, vec![rename("One"), rename("Two")]);

    let first = reduce_batch(&base, &env, &AssetCatalog::new()).expect("reduce");
    let first_bytes = canonical(&first.snapshot);
    let first_results = first.item_results.clone();

    for _ in 0..100 {
        let again = reduce_batch(&base, &env, &AssetCatalog::new()).expect("reduce");
        assert_eq!(canonical(&again.snapshot), first_bytes);
        assert_eq!(again.item_results, first_results);
        assert_eq!(again.previous_revision, first.previous_revision);
        assert_eq!(again.revision, first.revision);
    }
}

#[test]
fn serialization_round_trip_is_stable() {
    let base = empty_project::new("proj_det", "Start");
    let reduced = reduce_batch(
        &base,
        &envelope(0, vec![rename("Final")]),
        &AssetCatalog::new(),
    )
    .expect("reduce");

    let value = serde_json::to_value(&reduced.snapshot).expect("serialize");
    let back: ProjectSnapshot = serde_json::from_value(value).expect("deserialize");
    assert_eq!(canonical(&back), canonical(&reduced.snapshot));
    assert_eq!(back.revision, reduced.snapshot.revision);
    assert_eq!(back.name, "Final");
}

#[test]
fn long_sequence_is_deterministic_across_restarts() {
    // A long rename sequence must reduce to the same final state every time.
    let base = empty_project::new("proj_det", "0");
    let mut current = base;
    let mut expect_rev = 0u64;
    for i in 0..50 {
        let env = envelope(expect_rev, vec![rename(&format!("name-{i}"))]);
        let reduced = reduce_batch(&current, &env, &AssetCatalog::new()).expect("reduce");
        expect_rev += 1;
        assert_eq!(reduced.revision, expect_rev);
        current = reduced.snapshot;
    }
    assert_eq!(current.revision, 50);
    assert_eq!(current.name, "name-49");

    // Replay the same sequence from scratch and compare byte-for-byte.
    let mut replay = empty_project::new("proj_det", "0");
    for i in 0..50 {
        let env = envelope(i, vec![rename(&format!("name-{i}"))]);
        replay = reduce_batch(&replay, &env, &AssetCatalog::new())
            .expect("reduce")
            .snapshot;
    }
    assert_eq!(canonical(&replay), canonical(&current));
}
