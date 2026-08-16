//! Units and scalar-domain constants for the OKPCB coordinate system.
//!
//! Persisted geometry is integer-only:
//! - Distances in micrometres (`um`), typed as `i64`.
//! - Angles in millidegrees (`mdeg`), normalized to `[0, 360000)`.

/// A linear distance in micrometres. `i64` by contract.
pub type Um = i64;

/// An angle in millidegrees (1/1000 of a degree). `i64` by contract.
pub type Mdeg = i64;

/// Signed 2D point in micrometres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Point {
    pub x_um: Um,
    pub y_um: Um,
}

impl Point {
    pub const fn new(x_um: Um, y_um: Um) -> Self {
        Self { x_um, y_um }
    }
}

/// Coordinate-domain bounds (inclusive), per the v1 scalar contract.
pub const MIN_COORDINATE_UM: Um = -1_000_000_000;
pub const MAX_COORDINATE_UM: Um = 1_000_000_000;

/// Full-circle angle in millidegrees.
pub const FULL_CIRCLE_MDEG: Mdeg = 360_000;

/// Half-circle angle in millidegrees.
pub const HALF_CIRCLE_MDEG: Mdeg = 180_000;

/// Right angle in millidegrees.
pub const RIGHT_ANGLE_MDEG: Mdeg = 90_000;

/// Number of micrometres in one millimetre.
pub const UM_PER_MM: Um = 1_000;

/// Returns true when both coordinates of `p` are within the persisted domain.
pub fn in_domain(p: Point) -> bool {
    (MIN_COORDINATE_UM..=MAX_COORDINATE_UM).contains(&p.x_um)
        && (MIN_COORDINATE_UM..=MAX_COORDINATE_UM).contains(&p.y_um)
}
