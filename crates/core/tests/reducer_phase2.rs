//! Phase 2 reducer behavior tests (plan §7.1).

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::schema_ids;
use okpcb_contracts::validator::Validator;
use okpcb_contracts::wire::{MAX_REVISION, Operation, OperationEnvelope, ProjectSnapshot};
use okpcb_core::empty_project;
use okpcb_core::operation_support::is_phase2_enabled;
use okpcb_core::reduce_error::ReduceError;
use okpcb_core::reducer::reduce_batch;
use serde_json::json;

fn envelope(revision: u64, strict: bool, ops: Vec<Operation>) -> OperationEnvelope {
    OperationEnvelope {
        op_id: "op_test".to_string(),
        author: "agent:test".to_string(),
        expected_revision: revision,
        strict_drc: strict,
        operations: ops,
    }
}

fn rename(name: &str) -> Operation {
    Operation::SetProjectName {
        name: name.to_string(),
    }
}

fn snapshot_validator() -> Validator {
    let catalog = Catalog::load().expect("catalog");
    Validator::for_def(&catalog, schema_ids::PROJECT_SNAPSHOT, "ProjectSnapshot").expect("compile")
}

fn canonical(snap: &ProjectSnapshot) -> String {
    canonicalize(&serde_json::to_value(snap).expect("serialize")).expect("canonicalize")
}

#[test]
fn empty_snapshot_validates_against_schema() {
    let snap = empty_project::new("proj_a", "Empty");
    let value = serde_json::to_value(&snap).expect("serialize");
    let issues = snapshot_validator().validate(&value);
    assert!(
        issues.is_empty(),
        "empty snapshot must validate: {issues:?}"
    );
    assert_eq!(snap.revision, 0);
    assert_eq!(snap.schema_version, 2);
}

#[test]
fn set_project_name_changes_only_name_and_revision() {
    let base = empty_project::new("proj_a", "Original");
    let before = canonical(&base);

    let reduced =
        reduce_batch(&base, &envelope(0, false, vec![rename("Renamed")])).expect("reduce succeeds");

    assert_eq!(reduced.previous_revision, 0);
    assert_eq!(reduced.revision, 1);
    assert_eq!(reduced.snapshot.name, "Renamed");
    assert_eq!(reduced.snapshot.revision, 1);
    assert_eq!(reduced.snapshot.id, "proj_a");
    assert_eq!(reduced.item_results.len(), 1);
    assert_eq!(reduced.item_results[0].index, 0);
    assert_eq!(reduced.item_results[0].op_type, "set_project_name");
    assert_eq!(reduced.item_results[0].object_ids, vec!["proj_a"]);

    // Base is untouched.
    assert_eq!(canonical(&base), before);
}

#[test]
fn multiple_name_ops_execute_in_order_last_wins() {
    let base = empty_project::new("proj_a", "A");
    let reduced = reduce_batch(
        &base,
        &envelope(0, false, vec![rename("First"), rename("Second")]),
    )
    .expect("reduce succeeds");

    assert_eq!(reduced.revision, 1);
    assert_eq!(reduced.snapshot.name, "Second");
    assert_eq!(reduced.item_results.len(), 2);
    assert_eq!(reduced.item_results[0].index, 0);
    assert_eq!(reduced.item_results[1].index, 1);
    assert_eq!(reduced.item_results[0].object_ids, vec!["proj_a"]);
}

#[test]
fn deferred_operation_yields_unsupported_at_item_path() {
    let base = empty_project::new("proj_a", "A");
    let err = reduce_batch(
        &base,
        &envelope(0, false, vec![Operation::AddPart { part: json!({}) }]),
    )
    .unwrap_err();

    assert_eq!(
        err,
        ReduceError::UnsupportedOperation {
            index: 0,
            op_type: "add_part".to_string()
        }
    );
}

#[test]
fn valid_then_deferred_rolls_back_whole_batch() {
    let base = empty_project::new("proj_a", "A");
    let before = canonical(&base);

    let err = reduce_batch(
        &base,
        &envelope(
            0,
            false,
            vec![rename("New"), Operation::AddNet { net: json!({}) }],
        ),
    )
    .unwrap_err();

    assert_eq!(
        err,
        ReduceError::UnsupportedOperation {
            index: 1,
            op_type: "add_net".to_string()
        }
    );
    // No partial result is produced, and the base is untouched.
    assert_eq!(canonical(&base), before);
}

#[test]
fn stale_revision_fails() {
    let base = empty_project::new("proj_a", "A");
    // Base revision is 0, envelope expects 1.
    let err = reduce_batch(&base, &envelope(1, false, vec![rename("X")])).unwrap_err();
    assert_eq!(
        err,
        ReduceError::RevisionConflict {
            expected: 1,
            current: 0
        }
    );
}

#[test]
fn revision_overflow_fails_without_panic() {
    let mut base = empty_project::new("proj_a", "A");
    base.revision = MAX_REVISION;
    let err = reduce_batch(&base, &envelope(MAX_REVISION, false, vec![rename("X")])).unwrap_err();
    assert_eq!(
        err,
        ReduceError::RevisionOverflow {
            current: MAX_REVISION
        }
    );
}

#[test]
fn setting_same_name_still_advances_revision() {
    let base = empty_project::new("proj_a", "Same");
    let reduced =
        reduce_batch(&base, &envelope(0, false, vec![rename("Same")])).expect("reduce succeeds");
    assert_eq!(reduced.previous_revision, 0);
    assert_eq!(reduced.revision, 1);
    assert_eq!(reduced.snapshot.name, "Same");
}

#[test]
fn strict_drc_is_identical_for_drc_neutral_op() {
    let base = empty_project::new("proj_a", "A");
    let loose = reduce_batch(&base, &envelope(0, false, vec![rename("N")])).expect("loose");
    let strict = reduce_batch(&base, &envelope(0, true, vec![rename("N")])).expect("strict");

    assert_eq!(canonical(&loose.snapshot), canonical(&strict.snapshot));
    assert_eq!(loose.item_results, strict.item_results);
}

#[test]
fn support_matrix_only_enables_set_project_name() {
    assert!(is_phase2_enabled(&rename("x")));
    assert!(!is_phase2_enabled(&Operation::AddPart { part: json!({}) }));
    assert!(!is_phase2_enabled(&Operation::RemoveRegion {
        region_id: "r".to_string()
    }));
    assert!(!is_phase2_enabled(&Operation::SetFabProfile {
        profile: "jlcpcb".to_string()
    }));
}
