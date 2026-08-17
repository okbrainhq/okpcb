//! Archive membership and ZIP metadata tests.

mod common;

use okpcb_fab::gerber::emit_gerber_zip;

#[test]
fn zip_has_expected_members_in_order() {
    let input = common::demo_input();
    let (zip, manifest) = emit_gerber_zip(&input).expect("zip");

    // Parse member names from the manifest (ordered).
    let names: Vec<&str> = manifest.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "proj_demo-r1-F_Cu.gtl",
            "proj_demo-r1-B_Cu.gbl",
            "proj_demo-r1-F_Mask.gts",
            "proj_demo-r1-B_Mask.gbs",
            "proj_demo-r1-F_Paste.gtp",
            "proj_demo-r1-B_Paste.gbp",
            "proj_demo-r1-F_Silkscreen.gto",
            "proj_demo-r1-Edge_Cuts.gko",
            "proj_demo-r1-PTH.drl",
            "proj_demo-r1-NPTH.drl",
        ]
    );
    // The silk graphic is authored on the absolute `F.SilkS` layer, so no
    // bottom silk member is emitted.
    assert!(!names.iter().any(|n| n.ends_with("-B_Silkscreen.gbo")));

    // ZIP bytes are non-empty and deterministic.
    assert!(!zip.is_empty());
    let (zip2, _) = emit_gerber_zip(&input).expect("zip");
    assert_eq!(zip, zip2);
}
