//! Phase 6 fab operation wire type round-trip tests (frozen `set_fab_*` DTOs).

use okpcb_contracts::wire::{Operation, OperationEnvelope};
use serde_json::json;

#[test]
fn fab_operations_round_trip() {
    let envelope = OperationEnvelope {
        op_id: "op1".into(),
        author: "a".into(),
        expected_revision: 0,
        strict_drc: true,
        operations: vec![
            Operation::SetFabPart {
                fab_part: json!({
                    "part_id": "part_a",
                    "lcsc_part": "C12345",
                    "dnp": false,
                    "rotation_offset_mdeg": -90000,
                }),
            },
            Operation::SetFabProfile {
                profile: "jlcpcb".into(),
            },
        ],
    };
    let v = serde_json::to_value(&envelope).unwrap();
    let back: OperationEnvelope = serde_json::from_value(v).unwrap();
    assert_eq!(envelope, back);
}

#[test]
fn fab_operations_are_not_deferred() {
    let ops = [
        Operation::SetFabPart {
            fab_part: json!({"part_id": "a", "lcsc_part": null, "dnp": true, "rotation_offset_mdeg": 0}),
        },
        Operation::SetFabProfile {
            profile: "jlcpcb".into(),
        },
    ];
    for op in ops {
        assert!(!op.is_deferred());
    }
}
