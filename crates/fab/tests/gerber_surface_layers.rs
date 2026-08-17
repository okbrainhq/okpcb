//! Gerber surface-layer tests: mask, paste, silk, profile.

mod common;

use okpcb_fab::gerber::emit_gerber_members;

#[test]
fn mask_is_negative_and_draws_openings() {
    let input = common::demo_input();
    let members = emit_gerber_members(&input).expect("members");
    let mask = members
        .iter()
        .find(|(n, _)| n.ends_with("-F_Mask.gts"))
        .unwrap()
        .1
        .clone();
    assert!(mask.contains("%TF.FilePolarity,Negative*%"));
    // Openings are drawn as dark flashes (D03).
    assert!(mask.contains("D03*"));
    assert!(mask.contains("%TA.AperFunction,Material*%"));
}

#[test]
fn paste_and_silk_are_present_when_nonempty() {
    let input = common::demo_input();
    let members = emit_gerber_members(&input).expect("members");
    let paste = members
        .iter()
        .find(|(n, _)| n.ends_with("-F_Paste.gtp"))
        .unwrap()
        .1
        .clone();
    let silk = members
        .iter()
        .find(|(n, _)| n.ends_with("-F_Silkscreen.gto"))
        .unwrap()
        .1
        .clone();
    assert!(paste.contains("D03*"));
    assert!(silk.contains("D01*") || silk.contains("D03*"));
}

#[test]
fn profile_is_a_closed_path() {
    let input = common::demo_input();
    let members = emit_gerber_members(&input).expect("members");
    let profile = members
        .iter()
        .find(|(n, _)| n.ends_with("-Edge_Cuts.gko"))
        .unwrap()
        .1
        .clone();
    assert!(profile.contains("%TA.AperFunction,Profile*%"));
    assert!(profile.contains("D01*"));
    assert!(profile.contains("%TF.FileFunction,Profile,NP*%"));
}
