//! Manufacturing rule tests: minimum conductor width.

mod common;

#[test]
fn too_thin_trace_is_flagged() {
    let mut snapshot = common::demo_snapshot();
    // Set the trace width below the minimum (200um).
    snapshot.board.copper.traces[0].width_um = 100;
    let report = common::round_trip(&snapshot);
    assert!(
        report.errors.iter().any(|d| d.code == "FAB_CAM_WIDTH"),
        "expected a width violation: {:?}",
        report.errors.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}

#[test]
fn compliant_trace_passes() {
    let snapshot = common::demo_snapshot();
    let report = common::round_trip(&snapshot);
    assert!(!report.errors.iter().any(|d| d.code == "FAB_CAM_WIDTH"));
}
