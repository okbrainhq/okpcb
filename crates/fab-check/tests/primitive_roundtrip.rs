//! Primitive round-trip: emit the demo board, parse it back, assert a clean report.

mod common;

#[test]
fn demo_board_round_trips_clean() {
    let snapshot = common::demo_snapshot();
    let report = common::round_trip(&snapshot);
    assert!(
        !report.has_errors(),
        "round-trip errors: {:?}",
        report.errors.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
    assert_eq!(report.status, "pass");
    // Artifacts cover copper, mask, paste, silk, profile, and both drill files.
    let names: Vec<&str> = report.artifacts.iter().map(|a| a.name.as_str()).collect();
    assert!(names.iter().any(|n| n.ends_with("-F_Cu.gtl")));
    assert!(names.iter().any(|n| n.ends_with("-PTH.drl")));
    assert!(names.iter().any(|n| n.ends_with("-NPTH.drl")));
}

#[test]
fn report_is_stable_across_repeats() {
    let snapshot = common::demo_snapshot();
    let a = common::round_trip(&snapshot);
    let b = common::round_trip(&snapshot);
    assert_eq!(a.semantic_signature, b.semantic_signature);
    assert_eq!(a.status, b.status);
}
