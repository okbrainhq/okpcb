//! Export determinism: repeated emission is byte-identical.

mod common;

use okpcb_fab::{emit_all, gerber::emit_gerber_members};

#[test]
fn repeated_emission_is_byte_identical() {
    let input = common::demo_input();
    let a = emit_all(&input).expect("emit");
    let b = emit_all(&input).expect("emit");
    assert_eq!(a.bom, b.bom);
    assert_eq!(a.cpl, b.cpl);
    assert_eq!(a.gerber_zip, b.gerber_zip);
    assert_eq!(a.manifest, b.manifest);

    let m1 = emit_gerber_members(&input).expect("members");
    let m2 = emit_gerber_members(&input).expect("members");
    assert_eq!(m1, m2);
}
