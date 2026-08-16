//! Phase 3 circuit reducer operation tests (plan §5).

mod common;

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::wire::{Operation, OperationEnvelope, ProjectSnapshot};
use okpcb_core::reduce_error::ReduceError;
use okpcb_core::reducer::reduce_batch;
use serde_json::json;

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

fn reduce(
    base: &ProjectSnapshot,
    ops: Vec<Operation>,
) -> Result<okpcb_core::reducer::ReducedBatch, ReduceError> {
    let catalog = catalog_of(&[part_type_passive()]);
    reduce_batch(base, &envelope(base.revision, ops), &catalog)
}

fn canonical(snap: &ProjectSnapshot) -> String {
    canonicalize(&serde_json::to_value(snap).expect("serialize")).expect("canonicalize")
}

#[test]
fn add_part_creates_part_and_fab_row() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let reduced = reduce(
        &base,
        vec![Operation::AddPart {
            part: part("p1", "U1", &pt),
        }],
    )
    .expect("reduce");

    assert_eq!(reduced.snapshot.circuit.parts.len(), 1);
    assert_eq!(reduced.snapshot.fab.parts.len(), 1);
    assert_eq!(reduced.snapshot.fab.parts[0].part_id, "p1");
    assert_eq!(reduced.snapshot.fab.parts[0].lcsc_part, None);
    assert!(!reduced.snapshot.fab.parts[0].dnp);
    assert_eq!(reduced.item_results[0].object_ids, vec!["p1"]);
}

#[test]
fn add_part_rejects_duplicate_reference() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let err = reduce(
        &base,
        vec![
            Operation::AddPart {
                part: part("p1", "U1", &pt),
            },
            Operation::AddPart {
                part: part("p2", "U1", &pt),
            },
        ],
    )
    .unwrap_err();
    assert!(
        matches!(&err, ReduceError::Semantic { index: 1, path, .. } if path == "/part/reference"),
        "{err:?}"
    );
}

#[test]
fn add_part_rejects_unresolved_asset() {
    let base = base_snapshot();
    // A part type reference that is not in the catalog.
    let part_value = json!({
        "id": "p1", "reference": "U1", "value": "v",
        "part_type": {"id": "pt_missing", "version": 1, "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000"},
        "package_variant_id": "pkg"
    });
    let part = serde_json::from_value(part_value).expect("part");
    let err = reduce(&base, vec![Operation::AddPart { part }]).unwrap_err();
    assert!(matches!(&err, ReduceError::Semantic { .. }), "{err:?}");
}

#[test]
fn update_part_changes_only_reference_and_value() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let reduced = reduce(
        &base,
        vec![
            Operation::AddPart {
                part: part("p1", "U1", &pt),
            },
            Operation::UpdatePart {
                part_id: "p1".to_string(),
                reference: "U2".to_string(),
                value: "NEW".to_string(),
            },
        ],
    )
    .expect("reduce");

    let p = &reduced.snapshot.circuit.parts[0];
    assert_eq!(p.reference, "U2");
    assert_eq!(p.value, "NEW");
    assert_eq!(p.part_type.id, pt["id"]);
    assert_eq!(reduced.snapshot.fab.parts.len(), 1);
}

#[test]
fn remove_part_removes_part_and_fab_row() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let reduced = reduce(
        &base,
        vec![
            Operation::AddPart {
                part: part("p1", "U1", &pt),
            },
            Operation::RemovePart {
                part_id: "p1".to_string(),
            },
        ],
    )
    .expect("reduce");

    assert!(reduced.snapshot.circuit.parts.is_empty());
    assert!(reduced.snapshot.fab.parts.is_empty());
}

#[test]
fn remove_part_rejects_when_netted() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let err = reduce(
        &base,
        vec![
            Operation::AddNetClass {
                net_class: net_class("nc"),
            },
            Operation::AddPart {
                part: part("p1", "U1", &pt),
            },
            Operation::AddNet {
                net: net("n1", "N1", vec![pin("p1", "1"), pin("p1", "2")]),
            },
            Operation::RemovePart {
                part_id: "p1".to_string(),
            },
        ],
    )
    .unwrap_err();
    assert!(
        matches!(&err, ReduceError::Semantic { index: 3, .. }),
        "{err:?}"
    );
}

#[test]
fn net_crud_requires_net_class() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let err = reduce(
        &base,
        vec![
            Operation::AddPart {
                part: part("p1", "U1", &pt),
            },
            Operation::AddNet {
                net: net("n1", "N1", vec![pin("p1", "1"), pin("p1", "2")]),
            },
        ],
    )
    .unwrap_err();
    assert!(matches!(&err, ReduceError::Semantic { .. }), "{err:?}");
}

#[test]
fn set_no_connect_is_state_idempotent() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let reduced = reduce(
        &base,
        vec![
            Operation::AddPart {
                part: part("p1", "U1", &pt),
            },
            Operation::SetNoConnect {
                pin: pin("p1", "1"),
                present: true,
            },
            Operation::SetNoConnect {
                pin: pin("p1", "1"),
                present: true,
            },
        ],
    )
    .expect("reduce");

    assert_eq!(reduced.snapshot.circuit.no_connects.len(), 1);
}

#[test]
fn pin_cannot_be_netted_and_no_connected() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let err = reduce(
        &base,
        vec![
            Operation::AddNetClass {
                net_class: net_class("nc"),
            },
            Operation::AddPart {
                part: part("p1", "U1", &pt),
            },
            Operation::AddNet {
                net: net("n1", "N1", vec![pin("p1", "1"), pin("p1", "2")]),
            },
            Operation::SetNoConnect {
                pin: pin("p1", "1"),
                present: true,
            },
        ],
    )
    .unwrap_err();
    assert!(
        matches!(&err, ReduceError::Semantic { index: 3, .. }),
        "{err:?}"
    );
}

#[test]
fn net_class_remove_rejects_with_users() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let err = reduce(
        &base,
        vec![
            Operation::AddNetClass {
                net_class: net_class("nc"),
            },
            Operation::AddPart {
                part: part("p1", "U1", &pt),
            },
            Operation::AddNet {
                net: net("n1", "N1", vec![pin("p1", "1"), pin("p1", "2")]),
            },
            Operation::RemoveNetClass {
                net_class_id: "nc".to_string(),
            },
        ],
    )
    .unwrap_err();
    assert!(
        matches!(&err, ReduceError::Semantic { index: 3, .. }),
        "{err:?}"
    );
}

#[test]
fn migrate_preserves_identity_and_rejects_missing_pins() {
    let pt = part_type_passive();
    // A part type that lacks pin 2.
    let pt2 = common::finalize(json!({
        "id": "pt_one", "version": 1, "name": "one", "manufacturer": null,
        "pins": [{"number": "1", "name": "1", "type": "passive"}],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1"]}],
        "package_variants": [{
            "id": "pkg", "name": null,
            "footprint": common::fp_ref(&common::footprint_two_pad()),
            "pin_pad_map": [{"pin_number": "1", "pad_numbers": ["1"]}]
        }]
    }));
    let catalog = common::catalog_of(&[pt.clone(), pt2.clone()]);

    // Setup: add the part and a net connecting both pins.
    let reduced = reduce_batch(
        &base_snapshot(),
        &envelope(
            0,
            vec![
                Operation::AddNetClass {
                    net_class: net_class("nc"),
                },
                Operation::AddPart {
                    part: part("p1", "U1", &pt),
                },
                Operation::AddNet {
                    net: net("n1", "N1", vec![pin("p1", "1"), pin("p1", "2")]),
                },
            ],
        ),
        &catalog,
    )
    .expect("setup");
    let base = reduced.snapshot;

    // Migration that drops pin 2 while it is netted must fail.
    let err = reduce_batch(
        &base,
        &envelope(
            1,
            vec![Operation::MigratePartAsset {
                part_id: "p1".to_string(),
                part_type: common::fp_ref(&pt2),
                package_variant_id: "pkg".to_string(),
            }],
        ),
        &catalog,
    )
    .unwrap_err();
    assert!(matches!(&err, ReduceError::Semantic { .. }), "{err:?}");

    // A valid migration (to a part type that keeps both pins) succeeds.
    let pt3 = common::finalize(json!({
        "id": "pt_passive_v2", "version": 1, "name": "v2", "manufacturer": null,
        "pins": [
            {"number": "1", "name": "1", "type": "passive"},
            {"number": "2", "name": "2", "type": "passive"}
        ],
        "symbol_units": [{"id": "u", "name": null, "pin_numbers": ["1", "2"]}],
        "package_variants": [{
            "id": "pkg", "name": null,
            "footprint": common::fp_ref(&common::footprint_two_pad()),
            "pin_pad_map": [
                {"pin_number": "1", "pad_numbers": ["1"]},
                {"pin_number": "2", "pad_numbers": ["2"]}
            ]
        }]
    }));
    let catalog3 = common::catalog_of(std::slice::from_ref(&pt3));
    let reduced = reduce_batch(
        &base,
        &envelope(
            1,
            vec![Operation::MigratePartAsset {
                part_id: "p1".to_string(),
                part_type: common::fp_ref(&pt3),
                package_variant_id: "pkg".to_string(),
            }],
        ),
        &catalog3,
    )
    .expect("migrate");

    let p = &reduced.snapshot.circuit.parts[0];
    assert_eq!(p.reference, "U1");
    assert_eq!(p.value, "v");
    assert_eq!(p.part_type.id, "pt_passive_v2");
}

#[test]
fn repeated_reduction_is_byte_identical() {
    let base = base_snapshot();
    let pt = part_type_passive();
    let ops = vec![
        Operation::AddNetClass {
            net_class: net_class("nc"),
        },
        Operation::AddPart {
            part: part("p1", "U1", &pt),
        },
        Operation::AddNet {
            net: net("n1", "N1", vec![pin("p1", "1"), pin("p1", "2")]),
        },
        Operation::SetNoConnect {
            pin: pin("p1", "2"),
            present: false,
        },
    ];
    let a = reduce(&base, ops.clone()).expect("a");
    let b = reduce(&base, ops).expect("b");
    assert_eq!(canonical(&a.snapshot), canonical(&b.snapshot));
}
