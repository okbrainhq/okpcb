//! Connectivity tests: open and short detection via the independent checker.

mod common;

use okpcb_contracts::wire::{Net, PinRef, PointUm, Trace};

fn with_second_net(
    mut s: okpcb_contracts::wire::ProjectSnapshot,
) -> okpcb_contracts::wire::ProjectSnapshot {
    s.circuit.nets.push(Net {
        id: "net_2".into(),
        name: "NET_2".into(),
        net_class_id: "nc".into(),
        pins: vec![
            PinRef {
                part_id: "a".into(),
                pin_number: "1".into(),
            },
            PinRef {
                part_id: "b".into(),
                pin_number: "1".into(),
            },
        ],
    });
    s
}

#[test]
fn detects_open_net() {
    // net_2 (pin 1, SMD) has no copper: R1.pad1 (F.Cu) and R2.pad1 (B.Cu) are
    // separate, so the net is open.
    let snapshot = with_second_net(common::demo_snapshot());
    let report = common::round_trip(&snapshot);
    assert!(
        report.errors.iter().any(|d| d.code == "FAB_CAM_OPEN"),
        "expected an open net: {:?}",
        report.errors.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}

#[test]
fn detects_short_between_nets() {
    let mut snapshot = with_second_net(common::demo_snapshot());
    // A net_2 trace from R1.pad1 (20000,40000) that touches net_1's trace
    // (which starts at 23000,40000) bridges the two nets.
    snapshot.board.copper.traces.push(Trace {
        id: "t2".into(),
        net_id: "net_2".into(),
        layer: "F.Cu".into(),
        width_um: 200,
        start: PointUm {
            x_um: 20000,
            y_um: 40000,
        },
        path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
            to: PointUm {
                x_um: 23000,
                y_um: 40000,
            },
        }],
    });
    let report = common::round_trip(&snapshot);
    assert!(
        report.errors.iter().any(|d| d.code == "FAB_CAM_SHORT"),
        "expected a short: {:?}",
        report.errors.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}

#[test]
fn clean_board_has_no_open_or_short() {
    let snapshot = common::demo_snapshot();
    let report = common::round_trip(&snapshot);
    assert!(!report.errors.iter().any(|d| d.code == "FAB_CAM_OPEN"));
    assert!(!report.errors.iter().any(|d| d.code == "FAB_CAM_SHORT"));
}
