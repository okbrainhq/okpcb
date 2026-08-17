//! Gerber X2 header tests: units, format, file function/polarity, M02.

mod common;

use okpcb_fab::gerber::emit_gerber_members;

#[test]
fn every_file_has_canonical_skeleton() {
    let input = common::demo_input();
    let members = emit_gerber_members(&input).expect("members");
    assert!(!members.is_empty());
    for (name, text) in &members {
        assert!(text.contains("%FSLAX46Y46*%"), "{name}");
        assert!(text.contains("%MOMM*%"), "{name}");
        assert!(text.contains("%TF.Part,Single*%"), "{name}");
        assert!(
            text.contains("%TF.SameCoordinates,proj_demo-r1-jlcpcb*%"),
            "{name}"
        );
        assert!(text.contains("%TF.FileFunction,"), "{name}");
        assert!(text.contains("%TF.FilePolarity,"), "{name}");
        assert!(text.ends_with("M02*\n"), "{name}");
        assert!(!text.contains("CreationDate"), "{name}");
    }
}

#[test]
fn file_functions_and_polarities_are_exact() {
    let input = common::demo_input();
    let members = emit_gerber_members(&input).expect("members");
    let find = |suffix: &str| {
        members
            .iter()
            .find(|(n, _)| n.ends_with(suffix))
            .unwrap()
            .1
            .clone()
    };

    assert!(find("-F_Cu.gtl").contains("%TF.FileFunction,Copper,L1,Top,Mixed*%"));
    assert!(find("-F_Cu.gtl").contains("%TF.FilePolarity,Positive*%"));
    assert!(find("-B_Cu.gbl").contains("%TF.FileFunction,Copper,L2,Bot,Mixed*%"));
    assert!(find("-F_Mask.gts").contains("%TF.FileFunction,Soldermask,Top*%"));
    assert!(find("-F_Mask.gts").contains("%TF.FilePolarity,Negative*%"));
    assert!(find("-Edge_Cuts.gko").contains("%TF.FileFunction,Profile,NP*%"));
}
