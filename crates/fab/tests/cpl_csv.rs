//! CPL CSV tests: side/rotation/position transform, DNP omission.

mod common;

use okpcb_fab::csv::emit_cpl;

#[test]
fn cpl_includes_every_non_dnp_placement() {
    let input = common::demo_input();
    let cpl = emit_cpl(&input).expect("cpl");
    let text = String::from_utf8(cpl).expect("utf8");

    assert!(text.contains("Designator,Mid X,Mid Y,Rotation,Layer,Value,Package"));
    // R1 on Top at (20,40) mm, rotation 0.
    assert!(text.contains("R1"));
    assert!(text.contains("20.0000"));
    assert!(text.contains("40.0000"));
    assert!(text.contains("Top"));
    // R2 on Bottom, rotation 180.
    assert!(text.contains("R2"));
    assert!(text.contains("Bottom"));
    assert!(text.contains("180.000"));
    // R3 DNP omitted.
    assert!(!text.contains("R3"));
}
