//! Excellon parser tests.

use okpcb_fab_check::excellon::parse_member;

#[test]
fn parses_round_and_slot() {
    let drl = b"M48\n;TYPE=PTH\nFMAT,2\nMETRIC,LZ\nT01C0.300\nT02C0.500\n%\nG90\nG05\nT01\nX1.000Y2.000\nT02\nX3.000Y4.000G85X5.000Y4.000\nG05\nM30\n";
    let drills = parse_member(drl, Some("PTH")).expect("parse");
    assert_eq!(drills.len(), 2);
    assert!(drills[0].round.is_some());
    assert!(drills[1].slot.is_some());
    assert_eq!(drills[1].slot.as_ref().unwrap().width, 500);
}

#[test]
fn rejects_type_mismatch() {
    let drl =
        b"M48\n;TYPE=NPTH\nFMAT,2\nMETRIC,LZ\nT01C0.300\n%\nG90\nG05\nT01\nX1.000Y2.000\nM30\n";
    assert!(parse_member(drl, Some("PTH")).is_err());
}

#[test]
fn rejects_hit_without_tool() {
    let drl = b"M48\n;TYPE=PTH\nFMAT,2\nMETRIC,LZ\nT01C0.300\n%\nG90\nG05\nX1.000Y2.000\nM30\n";
    assert!(parse_member(drl, Some("PTH")).is_err());
}

#[test]
fn rejects_missing_m30() {
    let drl = b"M48\n;TYPE=PTH\nFMAT,2\nMETRIC,LZ\nT01C0.300\n%\nG90\nG05\nT01\nX1.000Y2.000\n";
    assert!(parse_member(drl, Some("PTH")).is_err());
}
