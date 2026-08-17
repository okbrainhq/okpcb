//! Excellon round/slot tests: PTH/NPTH split and G85 slots.

mod common;

use okpcb_fab::excellon::emit_excellon_members;

#[test]
fn pth_and_npth_are_split() {
    let input = common::demo_input();
    let members = emit_excellon_members(&input).expect("excellon");
    let names: Vec<&str> = members.iter().map(|(n, _)| n.as_str()).collect();
    assert!(names.iter().any(|n| n.ends_with("-PTH.drl")));
    assert!(names.iter().any(|n| n.ends_with("-NPTH.drl")));

    let pth = members
        .iter()
        .find(|(n, _)| n.ends_with("-PTH.drl"))
        .unwrap()
        .1
        .clone();
    let npth = members
        .iter()
        .find(|(n, _)| n.ends_with("-NPTH.drl"))
        .unwrap()
        .1
        .clone();

    assert!(pth.contains("M48"));
    assert!(pth.contains(";TYPE=PTH"));
    assert!(pth.contains("G85")); // slot is PTH
    assert!(pth.ends_with("M30\n"));
    assert!(npth.contains(";TYPE=NPTH"));
    assert!(!npth.contains("G85"));
}

#[test]
fn slot_uses_g85_canned_cycle() {
    let input = common::demo_input();
    let members = emit_excellon_members(&input).expect("excellon");
    let pth = members
        .iter()
        .find(|(n, _)| n.ends_with("-PTH.drl"))
        .unwrap()
        .1
        .clone();
    // The slot pad 4 has length 1500, width 500 -> centreline endpoints at ±500.
    assert!(pth.contains("G85"));
}
