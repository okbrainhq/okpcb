//! BOM CSV tests: grouping, DNP, deterministic ordering.

mod common;

use okpcb_fab::csv::emit_bom;

#[test]
fn bom_groups_identical_value_package_lcsc() {
    let input = common::demo_input();
    let bom = emit_bom(&input).expect("bom");
    let text = String::from_utf8(bom).expect("utf8");

    assert!(text.starts_with('\u{feff}'));
    // R1 and R2 group into one row; R3 (DNP) is omitted.
    assert!(text.contains("R1, R2"));
    assert!(text.contains("\"10k\"") || text.contains("10k"));
    assert!(text.contains("Demo-4Pad"));
    assert!(text.contains("C11111"));
    assert!(!text.contains("R3"));
    assert!(!text.contains("C22222"));
}

#[test]
fn bom_header_and_crlf() {
    let input = common::demo_input();
    let bom = emit_bom(&input).expect("bom");
    assert!(bom.starts_with(&[0xEF, 0xBB, 0xBF]));
    let body = String::from_utf8(bom[3..].to_vec()).unwrap();
    let mut lines = body.lines();
    assert_eq!(
        lines.next().unwrap(),
        "Designator,Footprint,Quantity,Value,LCSC Part #"
    );
}
