//! CSV parser tests.

use okpcb_fab_check::csv::{bom, cpl};

#[test]
fn parses_minimal_bom() {
    let bytes =
        b"\xEF\xBB\xBFDesignator,Footprint,Quantity,Value,LCSC Part #\r\nR1,Demo,1,10k,C11111\r\n";
    let groups = bom::parse_bom(bytes).expect("bom");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].designators, vec!["R1"]);
    assert_eq!(groups[0].quantity, 1);
    assert_eq!(groups[0].lcsc, "C11111");
}

#[test]
fn parses_grouped_bom() {
    let bytes = b"\xEF\xBB\xBFDesignator,Footprint,Quantity,Value,LCSC Part #\r\n\"R1, R2\",Demo,2,10k,C11111\r\n";
    let groups = bom::parse_bom(bytes).expect("bom");
    assert_eq!(groups[0].designators, vec!["R1", "R2"]);
    assert_eq!(groups[0].quantity, 2);
}

#[test]
fn parses_minimal_cpl() {
    let bytes = b"\xEF\xBB\xBFDesignator,Mid X,Mid Y,Rotation,Layer,Value,Package\r\nR1,20.0000,40.0000,0.000,Top,10k,Demo\r\n";
    let placements = cpl::parse_cpl(bytes).expect("cpl");
    assert_eq!(placements.len(), 1);
    assert_eq!(placements[0].designator, "R1");
    assert_eq!(placements[0].mid_x_um, 20000);
    assert_eq!(placements[0].mid_y_um, 40000);
    assert_eq!(placements[0].rotation_mdeg, 0);
}

#[test]
fn rejects_malformed_csv() {
    // Missing BOM.
    assert!(bom::parse_bom(b"Designator,Footprint,Quantity,Value,LCSC Part #\r\n").is_err());
    // Bad header.
    assert!(bom::parse_bom(b"\xEF\xBB\xBFWrong,Header\r\n").is_err());
    // Non-integer quantity.
    assert!(
        bom::parse_bom(
            b"\xEF\xBB\xBFDesignator,Footprint,Quantity,Value,LCSC Part #\r\nR1,Demo,x,10k,C1\r\n"
        )
        .is_err()
    );
    // Bare quote.
    assert!(cpl::parse_cpl(b"\xEF\xBB\xBFDesignator,Mid X,Mid Y,Rotation,Layer,Value,Package\r\nR1,20.0000,\"40.0000,0.000,Top,10k,Demo\r\n").is_err());
}
