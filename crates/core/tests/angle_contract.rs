//! Angle-normalization contract vectors (plan §3.1).

use okpcb_core::angle::{normalize_angle_mdeg, normalize_signed_offset_mdeg};

#[test]
fn euclidean_normalization() {
    assert_eq!(normalize_angle_mdeg(-1), 359_999);
    assert_eq!(normalize_angle_mdeg(0), 0);
    assert_eq!(normalize_angle_mdeg(359_999), 359_999);
    assert_eq!(normalize_angle_mdeg(360_000), 0);
    assert_eq!(normalize_angle_mdeg(720_001), 1);
    assert_eq!(normalize_angle_mdeg(-360_000), 0);
    assert_eq!(normalize_angle_mdeg(-720_000), 0);
}

#[test]
fn signed_offset_normalization() {
    assert_eq!(normalize_signed_offset_mdeg(0), 0);
    assert_eq!(normalize_signed_offset_mdeg(90_000), 90_000);
    assert_eq!(normalize_signed_offset_mdeg(180_000), -180_000);
    assert_eq!(normalize_signed_offset_mdeg(-180_000), -180_000);
    assert_eq!(normalize_signed_offset_mdeg(-1), -1);
    assert_eq!(normalize_signed_offset_mdeg(179_999), 179_999);
}

#[test]
fn normalization_is_idempotent_and_bounded() {
    for raw in [
        -1_080_001, -720_001, -1, 0, 359_999, 360_000, 720_001, 1_080_000,
    ] {
        let once = normalize_angle_mdeg(raw);
        assert!(
            (0..360_000).contains(&once),
            "normalized angle out of range: {raw}"
        );
        assert_eq!(normalize_angle_mdeg(once), once, "not idempotent for {raw}");
    }
}
