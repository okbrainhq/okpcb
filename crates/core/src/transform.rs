//! Deterministic fixed-point (Q32) placement transforms.
//!
//! Persisted geometry is integer-only; rotation uses a normative Q32
//! fixed-point representation with round-half-away-from-zero rounding, and the
//! four cardinal coefficients are forced exactly.

use crate::angle::normalize_angle_mdeg;
use crate::layer::Side;
use crate::units::{HALF_CIRCLE_MDEG, Mdeg, Point, Um};

/// Q32 scale factor: `2^32 = 4294967296`.
pub const Q: i128 = 1 << 32;

/// Arc sweep direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArcDirection {
    Clockwise,
    CounterClockwise,
}

impl ArcDirection {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "cw" => Some(ArcDirection::Clockwise),
            "ccw" => Some(ArcDirection::CounterClockwise),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ArcDirection::Clockwise => "cw",
            ArcDirection::CounterClockwise => "ccw",
        }
    }

    /// The reverse sweep direction (mirroring on a back placement flips it).
    pub fn reversed(self) -> Self {
        match self {
            ArcDirection::Clockwise => ArcDirection::CounterClockwise,
            ArcDirection::CounterClockwise => ArcDirection::Clockwise,
        }
    }
}

/// Round a finite float half-away-from-zero and truncate to `i64`.
fn round_half_away_from_zero(x: f64) -> i64 {
    if x >= 0.0 {
        (x + 0.5).floor() as i64
    } else {
        (x - 0.5).ceil() as i64
    }
}

/// Q32 cosine coefficient. Cardinal angles are forced exactly.
pub fn cos_coef(angle: Mdeg) -> i64 {
    match normalize_angle_mdeg(angle) {
        0 => Q as i64,
        90_000 => 0,
        180_000 => -(Q as i64),
        270_000 => 0,
        a => {
            let theta = (a as f64) * std::f64::consts::PI / HALF_CIRCLE_MDEG as f64;
            round_half_away_from_zero(theta.cos() * (Q as f64))
        }
    }
}

/// Q32 sine coefficient. Cardinal angles are forced exactly.
pub fn sin_coef(angle: Mdeg) -> i64 {
    match normalize_angle_mdeg(angle) {
        0 => 0,
        90_000 => Q as i64,
        180_000 => 0,
        270_000 => -(Q as i64),
        a => {
            let theta = (a as f64) * std::f64::consts::PI / HALF_CIRCLE_MDEG as f64;
            round_half_away_from_zero(theta.sin() * (Q as f64))
        }
    }
}

/// Signed division with round-half-away-from-zero: `sign(n) * floor((|n| + Q/2) / Q)`.
fn round_div_half_away(n: i128) -> i64 {
    let sign = if n < 0 { -1i128 } else { 1i128 };
    (sign * ((n.abs() + Q / 2) / Q)) as i64
}

/// Rotate an integer vector by `angle` (millidegrees) with Q32 rounding.
pub fn rotate(angle: Mdeg, x: Um, y: Um) -> Point {
    let c = cos_coef(angle) as i128;
    let s = sin_coef(angle) as i128;
    let x = x as i128;
    let y = y as i128;
    // Do not round x*C and y*S separately; round each combined coordinate once.
    let rx_num = x * c - y * s;
    let ry_num = x * s + y * c;
    Point::new(round_div_half_away(rx_num), round_div_half_away(ry_num))
}

/// Transform a footprint-local point to board coordinates.
///
/// `local = p - origin`, then:
/// - front: `world = position + rotate(rotation, local.x, local.y)`
/// - back:  `world = position + rotate(rotation, -local.x, local.y)`
///
/// Mirroring always precedes placement rotation.
pub fn transform_point(
    position: Point,
    rotation: Mdeg,
    side: Side,
    origin: Point,
    local: Point,
) -> Point {
    let lx = local.x_um - origin.x_um;
    let ly = local.y_um - origin.y_um;
    let (mx, my) = match side {
        Side::Front => (lx, ly),
        Side::Back => (-lx, ly),
    };
    let r = rotate(rotation, mx, my);
    Point::new(position.x_um + r.x_um, position.y_um + r.y_um)
}

/// Resolve a local oriented-primitive angle to a board angle.
///
/// - front: `normalize(rotation + a)`
/// - back:  `normalize(rotation + 180000 - a)`
pub fn resolve_orientation(rotation: Mdeg, side: Side, local_angle: Mdeg) -> Mdeg {
    match side {
        Side::Front => normalize_angle_mdeg(rotation + local_angle),
        Side::Back => normalize_angle_mdeg(rotation + HALF_CIRCLE_MDEG - local_angle),
    }
}

/// Resolve an arc sweep direction (reversed by a back placement).
pub fn resolve_arc_direction(side: Side, direction: ArcDirection) -> ArcDirection {
    match side {
        Side::Front => direction,
        Side::Back => direction.reversed(),
    }
}

/// Doubled signed area of a ring. Positive = counter-clockwise.
fn signed_area_doubled(ring: &[Point]) -> i128 {
    if ring.len() < 3 {
        return 0;
    }
    let mut sum = 0i128;
    for (i, p) in ring.iter().enumerate() {
        let q = ring[(i + 1) % ring.len()];
        sum += (p.x_um as i128) * (q.y_um as i128) - (q.x_um as i128) * (p.y_um as i128);
    }
    sum
}

/// Whether a ring is counter-clockwise.
pub fn is_ccw(ring: &[Point]) -> bool {
    signed_area_doubled(ring) > 0
}

/// Transform every vertex of a ring into board coordinates.
pub fn transform_ring(
    position: Point,
    rotation: Mdeg,
    side: Side,
    origin: Point,
    ring: &[Point],
) -> Vec<Point> {
    ring.iter()
        .map(|p| transform_point(position, rotation, side, origin, *p))
        .collect()
}

/// Rewind an outer ring to canonical counter-clockwise winding.
///
/// A back placement mirrors the ring, reversing its winding; canonical output
/// restores CCW for outer rings (hole rewinding is a later-phase concern).
pub fn rewind_outer_ccw(ring: &[Point]) -> Vec<Point> {
    if is_ccw(ring) {
        ring.to_vec()
    } else {
        ring.iter().rev().copied().collect()
    }
}
