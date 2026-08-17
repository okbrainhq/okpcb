//! Gerber parser tests (minimal fixtures).

use okpcb_fab_check::gerber::parse_member;

#[test]
fn parses_minimal_gerber_flash() {
    let gbr = b"G04 c*\n%FSLAX46Y46*%\n%MOMM*%\n%TF.FileFunction,Copper,L1,Top,Mixed*%\n%TF.FilePolarity,Positive*%\n%ADD10C,0.600000*%\nD10*\nX1000000Y2000000D03*\nM02*\n";
    let layer = parse_member("demo-F_Cu.gtl", gbr).expect("parse");
    assert_eq!(layer.function, "Copper,L1,Top,Mixed");
    assert_eq!(layer.objects.len(), 1);
    assert!(matches!(
        layer.objects[0].geometry,
        okpcb_fab_check::model::CamGeometry::Disk { .. }
    ));
}

#[test]
fn parses_stroke_and_region() {
    let gbr = b"G04 c*\n%FSLAX46Y46*%\n%MOMM*%\n%TF.FileFunction,Copper,L1,Top,Mixed*%\n%TF.FilePolarity,Positive*%\n%ADD10C,0.200000*%\nD10*\nX0Y0D02*\nX1000000Y0D01*\nG36*\n%LPD*%\nG01*\nX2000000Y2000000D02*\nX3000000Y2000000D01*\nX3000000Y3000000D01*\nX2000000Y3000000D01*\nG37*\nM02*\n";
    let layer = parse_member("demo-F_Cu.gtl", gbr).expect("parse");
    assert!(layer.objects.iter().any(|o| matches!(
        o.geometry,
        okpcb_fab_check::model::CamGeometry::Capsule { .. }
    )));
    assert!(layer.objects.iter().any(|o| matches!(
        o.geometry,
        okpcb_fab_check::model::CamGeometry::Region { .. }
    )));
}

#[test]
fn rejects_missing_m02() {
    let gbr = b"%FSLAX46Y46*%\n%MOMM*%\n%ADD10C,0.6*%\nD10*\nX0Y0D03*\n";
    assert!(parse_member("demo-F_Cu.gtl", gbr).is_err());
}

#[test]
fn rejects_undefined_dcode() {
    let gbr = b"%FSLAX46Y46*%\n%MOMM*%\nX0Y0D03*\nM02*\n";
    assert!(parse_member("demo-F_Cu.gtl", gbr).is_err());
}
