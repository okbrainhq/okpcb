//! Plane connectivity: a region that joins two pads must close the net.

mod common;

use okpcb_contracts::wire::PointUm;

#[test]
fn region_only_connection_closes_net() {
    let mut snapshot = common::demo_snapshot();
    // Remove the trace so the net is only joined by a region overlapping both pads.
    snapshot.board.copper.traces.clear();
    snapshot.board.copper.vias.clear();
    // Add a region on F.Cu that overlaps R1.pad1 (at 20000,40000) and
    // R2.pad1 (at 60000,40000).
    snapshot.board.copper.regions.clear();
    snapshot
        .board
        .copper
        .regions
        .push(okpcb_contracts::wire::ConductiveRegion {
            id: "plane".into(),
            zone_intent_id: None,
            net_id: "net_1".into(),
            layer: "F.Cu".into(),
            rings: vec![vec![
                PointUm {
                    x_um: 15000,
                    y_um: 35000,
                },
                PointUm {
                    x_um: 65000,
                    y_um: 35000,
                },
                PointUm {
                    x_um: 65000,
                    y_um: 45000,
                },
                PointUm {
                    x_um: 15000,
                    y_um: 45000,
                },
            ]],
        });

    let report = common::round_trip(&snapshot);
    assert!(
        !report.errors.iter().any(|d| d.code == "FAB_CAM_OPEN"),
        "region should close the net: {:?}",
        report.errors.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}
