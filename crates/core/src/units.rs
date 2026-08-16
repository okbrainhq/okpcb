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

/// A positive 2D size in micrometres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Size {
    pub w_um: Um,
    pub h_um: Um,
}

impl Size {
    pub const fn new(w_um: Um, h_um: Um) -> Self {
        Self { w_um, h_um }
    }
}

/// An inclusive axis-aligned bounds box in micrometres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Bounds {
    pub min_x: Um,
    pub min_y: Um,
    pub max_x: Um,
    pub max_y: Um,
}

impl Bounds {
    pub const fn new(min_x: Um, min_y: Um, max_x: Um, max_y: Um) -> Self {
        Self {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    /// An empty (invalid) bounds box that unions to any other box.
    pub fn empty() -> Self {
        Self {
            min_x: Um::MAX,
            min_y: Um::MAX,
            max_x: Um::MIN,
            max_y: Um::MIN,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.min_x > self.max_x || self.min_y > self.max_y
    }

    /// The bounds of a single point.
    pub fn from_point(p: Point) -> Self {
        Self::new(p.x_um, p.y_um, p.x_um, p.y_um)
    }

    /// The bounds of a rectangle centered at `center` with the given half
    /// extents (inclusive).
    pub fn centered(center: Point, half_x: Um, half_y: Um) -> Self {
        Self::new(
            center.x_um - half_x,
            center.y_um - half_y,
            center.x_um + half_x,
            center.y_um + half_y,
        )
    }

    /// Union with another box.
    pub fn union(&self, other: &Bounds) -> Bounds {
        if self.is_empty() {
            return *other;
        }
        if other.is_empty() {
            return *self;
        }
        Bounds::new(
            self.min_x.min(other.min_x),
            self.min_y.min(other.min_y),
            self.max_x.max(other.max_x),
            self.max_y.max(other.max_y),
        )
    }

    /// Grow the box by `amount` on every side.
    pub fn expand(&self, amount: Um) -> Bounds {
        if self.is_empty() {
            return *self;
        }
        Bounds::new(
            self.min_x - amount,
            self.min_y - amount,
            self.max_x + amount,
            self.max_y + amount,
        )
    }

    /// Whether `p` lies inside (inclusive) this box.
    pub fn contains(&self, p: Point) -> bool {
        p.x_um >= self.min_x && p.x_um <= self.max_x && p.y_um >= self.min_y && p.y_um <= self.max_y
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
