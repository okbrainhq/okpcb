//! Angle normalization (integer millidegrees).
//!
//! Persisted absolute angles are normalized to `[0, 360000)` with Euclidean
//! modulo. Signed fab offsets normalize to `[-180000, 180000)`.

use crate::units::{FULL_CIRCLE_MDEG, HALF_CIRCLE_MDEG, Mdeg};

/// Normalize an angle into `[0, 360000)` using Euclidean modulo.
///
/// Examples: `-1 -> 359999`, `360000 -> 0`, `720001 -> 1`.
pub fn normalize_angle_mdeg(angle: Mdeg) -> Mdeg {
    ((angle % FULL_CIRCLE_MDEG) + FULL_CIRCLE_MDEG) % FULL_CIRCLE_MDEG
}

/// Normalize a signed fab offset into `[-180000, 180000)`.
///
/// Implemented as `normalize(raw + 180000) - 180000`.
pub fn normalize_signed_offset_mdeg(raw: Mdeg) -> Mdeg {
    normalize_angle_mdeg(raw + HALF_CIRCLE_MDEG) - HALF_CIRCLE_MDEG
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn euclidean_normalization_vectors() {
        assert_eq!(normalize_angle_mdeg(-1), 359_999);
        assert_eq!(normalize_angle_mdeg(0), 0);
        assert_eq!(normalize_angle_mdeg(359_999), 359_999);
        assert_eq!(normalize_angle_mdeg(360_000), 0);
        assert_eq!(normalize_angle_mdeg(720_001), 1);
        assert_eq!(normalize_angle_mdeg(-360_000), 0);
        assert_eq!(normalize_angle_mdeg(-360_001), 359_999);
    }

    #[test]
    fn signed_offset_normalization_vectors() {
        assert_eq!(normalize_signed_offset_mdeg(0), 0);
        assert_eq!(normalize_signed_offset_mdeg(180_000), -180_000);
        assert_eq!(normalize_signed_offset_mdeg(179_999), 179_999);
        assert_eq!(normalize_signed_offset_mdeg(-180_000), -180_000);
        assert_eq!(normalize_signed_offset_mdeg(-180_001), 179_999);
    }
}
