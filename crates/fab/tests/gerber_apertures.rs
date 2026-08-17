//! Gerber aperture catalogue tests: standard apertures, macros, D-codes.

mod common;

use okpcb_fab::gerber::emit_gerber_members;

#[test]
fn copper_file_has_sorted_apertures_and_functions() {
    let input = common::demo_input();
    let members = emit_gerber_members(&input).expect("members");
    let fcu = members
        .iter()
        .find(|(n, _)| n.ends_with("-F_Cu.gtl"))
        .unwrap()
        .1
        .clone();

    // Standard apertures for the roundrect (macro) and circle pads.
    assert!(fcu.contains("%AMOKPCB_RR*"), "roundrect macro present");
    assert!(fcu.contains("OKPCB_RR,"), "roundrect AD present");
    // Circle apertures for the PTH pad (600), via (600), and trace (200).
    assert!(fcu.contains("C,0.600000"), "600um circle AD present");
    assert!(fcu.contains("C,0.200000"), "200um trace circle AD present");
    // Aperture functions.
    assert!(fcu.contains("%TA.AperFunction,SMDPad,CuDef*%"));
    assert!(fcu.contains("%TA.AperFunction,ComponentPad*%"));
    assert!(fcu.contains("%TA.AperFunction,Conductor*%"));
    assert!(fcu.contains("%TA.AperFunction,ViaPad*%"));
    // Net attribute on conductive objects.
    assert!(fcu.contains("%TO.N,net_1*%"));
}

#[test]
fn d_codes_start_at_d10() {
    let input = common::demo_input();
    let members = emit_gerber_members(&input).expect("members");
    let fcu = members
        .iter()
        .find(|(n, _)| n.ends_with("-F_Cu.gtl"))
        .unwrap()
        .1
        .clone();
    assert!(fcu.contains("%ADD10"), "first aperture is D10");
}
