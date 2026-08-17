//! Phase 6 fab operation reducer integration tests.

use okpcb_contracts::wire::{AssetRef, CircuitPart, FabPart, Operation, OperationEnvelope};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::empty_project;
use okpcb_core::reduce_error::ReduceError;
use okpcb_core::reducer::reduce_batch;
use serde_json::json;

fn envelope(ops: Vec<Operation>) -> OperationEnvelope {
    OperationEnvelope {
        op_id: "op".into(),
        author: "a".into(),
        expected_revision: 0,
        strict_drc: false,
        operations: ops,
    }
}

fn base_with_part() -> okpcb_contracts::wire::ProjectSnapshot {
    let mut p = empty_project::new("proj_a", "A");
    p.circuit.parts.push(CircuitPart {
        id: "a".to_string(),
        reference: "R1".to_string(),
        value: "v".to_string(),
        part_type: AssetRef {
            id: "pt".to_string(),
            version: 1,
            digest: "d".to_string(),
        },
        package_variant_id: "pkg".to_string(),
    });
    p.fab.parts.push(FabPart {
        part_id: "a".to_string(),
        lcsc_part: None,
        dnp: false,
        rotation_offset_mdeg: 0,
    });
    p
}

#[test]
fn set_fab_part_updates_through_reducer() {
    let base = base_with_part();
    let reduced = reduce_batch(
        &base,
        &envelope(vec![Operation::SetFabPart {
            fab_part: json!({
                "part_id": "a", "lcsc_part": "C12345", "dnp": true,
                "rotation_offset_mdeg": 180000,
            }),
        }]),
        &AssetCatalog::new(),
    )
    .expect("reduce");

    let row = reduced
        .snapshot
        .fab
        .parts
        .iter()
        .find(|r| r.part_id == "a")
        .unwrap();
    assert_eq!(row.lcsc_part.as_deref(), Some("C12345"));
    assert!(row.dnp);
    assert_eq!(row.rotation_offset_mdeg, -180_000);
}

#[test]
fn set_fab_part_unknown_part_is_semantic_error() {
    let base = empty_project::new("proj_a", "A");
    let err = reduce_batch(
        &base,
        &envelope(vec![Operation::SetFabPart {
            fab_part: json!({
                "part_id": "nope", "lcsc_part": null, "dnp": false, "rotation_offset_mdeg": 0,
            }),
        }]),
        &AssetCatalog::new(),
    )
    .unwrap_err();
    assert!(matches!(err, ReduceError::Semantic { index: 0, .. }));
}

#[test]
fn set_fab_profile_rejects_unknown_profile() {
    let base = empty_project::new("proj_a", "A");
    let err = reduce_batch(
        &base,
        &envelope(vec![Operation::SetFabProfile {
            profile: "pcbway".into(),
        }]),
        &AssetCatalog::new(),
    )
    .unwrap_err();
    assert!(matches!(err, ReduceError::Semantic { .. }));
}
