//! Phase 5 operation wire type round-trip tests.

use okpcb_contracts::wire::{Operation, OperationEnvelope, PointUm, Trace, Via};

#[test]
fn copper_operations_round_trip() {
    let trace = Trace {
        id: "t1".into(),
        net_id: "n1".into(),
        layer: "F.Cu".into(),
        width_um: 200,
        start: PointUm { x_um: 0, y_um: 0 },
        path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
            to: PointUm {
                x_um: 1000,
                y_um: 0,
            },
        }],
    };
    let via = Via {
        id: "v1".into(),
        net_id: "n1".into(),
        position: PointUm {
            x_um: 1000,
            y_um: 1000,
        },
        diameter_um: 600,
        drill_um: 300,
        span: vec!["F.Cu".into(), "B.Cu".into()],
    };
    let envelope = OperationEnvelope {
        op_id: "op1".into(),
        author: "a".into(),
        expected_revision: 0,
        strict_drc: true,
        operations: vec![
            Operation::AddTrace { trace },
            Operation::AddVia { via },
            Operation::RemoveTrace {
                trace_id: "t1".into(),
            },
        ],
    };
    let v = serde_json::to_value(&envelope).unwrap();
    let back: OperationEnvelope = serde_json::from_value(v).unwrap();
    assert_eq!(envelope, back);

    // `add_trace` is no longer deferred.
    assert!(!matches!(
        envelope.operations[0],
        Operation::SetFabPart { .. }
    ));
}
