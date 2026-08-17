//! Decimal formatting and jlcpcb profile vector tests.

mod common;

use okpcb_fab::JlcpcbV1;
use okpcb_fab::decimal::{format_fixed, format_fixed_exact, gerber_coord_um};

#[test]
fn decimal_vectors() {
    assert_eq!(format_fixed(1200, 1000, 6).unwrap(), "1.200000");
    assert_eq!(format_fixed(0, 1000, 3).unwrap(), "0.000");
    assert_eq!(format_fixed(-90_000, 1000, 3).unwrap(), "-90.000");
    assert_eq!(format_fixed_exact(180_000, 1000, 3).unwrap(), "180.000");
}

#[test]
fn gerber_coordinate_range_rejects_overflow() {
    assert!(gerber_coord_um(1_000_000).is_ok());
    assert!(gerber_coord_um(3_000_000).is_err());
}

#[test]
fn profile_origin_is_outline_min() {
    let input = common::demo_input();
    assert_eq!(input.origin.x_um, 0);
    assert_eq!(input.origin.y_um, 0);
    assert_eq!(JlcpcbV1::assembly_rotation_mdeg(0, "B", 0), 180_000);
}
