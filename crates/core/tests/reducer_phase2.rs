//! Phase 2/3 reducer behavior tests (plan §7.1, §5).
//!
//! The reducer now enables the eleven Phase 3 circuit/asset operations in
//! addition to `set_project_name`; still-deferred Phase 4+ operations are
//! rejected as `SEMANTIC_INVALID`.

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::schema_ids;
use okpcb_contracts::validator::Validator;
use okpcb_contracts::wire::{MAX_REVISION, Operation, OperationEnvelope, ProjectSnapshot};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::empty_project;
use okpcb_core::operation_support::is_phase3_enabled;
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

    let reduced = reduce_batch(
        &base,
        &envelope(0, false, vec![rename("Renamed")]),
        &AssetCatalog::new(),
    )
    .expect("reduce succeeds");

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
        &AssetCatalog::new(),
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
        &envelope(
            0,
            false,
            vec![Operation::PlacePart {
                part_id: "p".to_string(),
                position: json!({"x_um": 0, "y_um": 0}),
                rotation_mdeg: 0,
                side: "F".to_string(),
            }],
        ),
        &AssetCatalog::new(),
    )
    .unwrap_err();

    assert_eq!(
        err,
        ReduceError::UnsupportedOperation {
            index: 0,
            op_type: "place_part".to_string()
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
            vec![
                rename("New"),
                Operation::SetOutline {
                    outline: json!({"contours": []}),
                },
            ],
        ),
        &AssetCatalog::new(),
    )
    .unwrap_err();

    assert_eq!(
        err,
        ReduceError::UnsupportedOperation {
            index: 1,
            op_type: "set_outline".to_string()
        }
    );
    // No partial result is produced, and the base is untouched.
    assert_eq!(canonical(&base), before);
}

#[test]
fn stale_revision_fails() {
    let base = empty_project::new("proj_a", "A");
    // Base revision is 0, envelope expects 1.
    let err = reduce_batch(
        &base,
        &envelope(1, false, vec![rename("X")]),
        &AssetCatalog::new(),
    )
    .unwrap_err();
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
    let err = reduce_batch(
        &base,
        &envelope(MAX_REVISION, false, vec![rename("X")]),
        &AssetCatalog::new(),
    )
    .unwrap_err();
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
    let reduced = reduce_batch(
        &base,
        &envelope(0, false, vec![rename("Same")]),
        &AssetCatalog::new(),
    )
    .expect("reduce succeeds");
    assert_eq!(reduced.previous_revision, 0);
    assert_eq!(reduced.revision, 1);
    assert_eq!(reduced.snapshot.name, "Same");
}

#[test]
fn strict_drc_is_identical_for_drc_neutral_op() {
    let base = empty_project::new("proj_a", "A");
    let loose = reduce_batch(
        &base,
        &envelope(0, false, vec![rename("N")]),
        &AssetCatalog::new(),
    )
    .expect("loose");
    let strict = reduce_batch(
        &base,
        &envelope(0, true, vec![rename("N")]),
        &AssetCatalog::new(),
    )
    .expect("strict");

    assert_eq!(canonical(&loose.snapshot), canonical(&strict.snapshot));
    assert_eq!(loose.item_results, strict.item_results);
}

#[test]
fn support_matrix_enables_phase3_operations() {
    assert!(is_phase3_enabled(&rename("x")));
    assert!(is_phase3_enabled(&Operation::AddPart {
        part: serde_json::from_value(json!({
            "id": "p", "reference": "U1", "value": "v",
            "part_type": {"id": "pt", "version": 1, "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000"},
            "package_variant_id": "v"
        }))
        .unwrap()
    }));
    assert!(is_phase3_enabled(&Operation::AddNet {
        net: serde_json::from_value(json!({
            "id": "n", "name": "N", "net_class_id": "nc", "pins": []
        }))
        .unwrap()
    }));
    assert!(!is_phase3_enabled(&Operation::PlacePart {
        part_id: "r".to_string(),
        position: json!({"x_um": 0, "y_um": 0}),
        rotation_mdeg: 0,
        side: "F".to_string(),
    }));
    assert!(!is_phase3_enabled(&Operation::SetFabProfile {
        profile: "jlcpcb".to_string()
    }));
}
