//! Checker-owned fixed-point (Q32) transform math (plan §11.6).
//!
//! This is an independent re-implementation of the frozen Q32 placement rules;
//! it does not import or reuse `okpcb-core`. Cardinal angles are forced exactly;
//! all other angles use the same Q32 fixed-point convention.

/// Q32 scale factor.
pub const Q: i128 = 1 << 32;

/// A signed coordinate pair in micrometres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Pt {
    pub x: i64,
    pub y: i64,
}

impl Pt {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }
}

fn round_half_away(x: f64) -> i64 {
    if x >= 0.0 {
        (x + 0.5).floor() as i64
    } else {
        (x - 0.5).ceil() as i64
    }
}

/// Normalize an angle into `[0, 360000)`.
pub fn normalize_angle(angle: i64) -> i64 {
    angle.rem_euclid(360_000)
}

/// Q32 cosine coefficient with cardinal forcing.
pub fn cos_coef(angle: i64) -> i64 {
    match normalize_angle(angle) {
        0 => Q as i64,
        90_000 => 0,
        180_000 => -(Q as i64),
        270_000 => 0,
        a => {
            let theta = (a as f64) * std::f64::consts::PI / 180_000.0;
            round_half_away(theta.cos() * (Q as f64))
        }
    }
}

/// Q32 sine coefficient with cardinal forcing.
pub fn sin_coef(angle: i64) -> i64 {
    match normalize_angle(angle) {
        0 => 0,
        90_000 => Q as i64,
        180_000 => 0,
        270_000 => -(Q as i64),
        a => {
            let theta = (a as f64) * std::f64::consts::PI / 180_000.0;
            round_half_away(theta.sin() * (Q as f64))
        }
    }
}

fn round_div_half_away(n: i128) -> i64 {
    let sign = if n < 0 { -1i128 } else { 1i128 };
    (sign * ((n.abs() + Q / 2) / Q)) as i64
}

/// Rotate a vector by `angle` (millidegrees).
pub fn rotate(angle: i64, x: i64, y: i64) -> Pt {
    let c = cos_coef(angle) as i128;
    let s = sin_coef(angle) as i128;
    let x = x as i128;
    let y = y as i128;
    let rx = x * c - y * s;
    let ry = x * s + y * c;
    Pt::new(round_div_half_away(rx), round_div_half_away(ry))
}

/// Placement side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Front,
    Back,
}

impl Side {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "F" => Some(Side::Front),
            "B" => Some(Side::Back),
            _ => None,
        }
    }
}

/// Transform a footprint-local point to board coordinates (mirror-then-rotate).
pub fn transform_point(position: Pt, rotation: i64, side: Side, origin: Pt, local: Pt) -> Pt {
    let lx = local.x - origin.x;
    let ly = local.y - origin.y;
    let (mx, my) = match side {
        Side::Front => (lx, ly),
        Side::Back => (-lx, ly),
    };
    let r = rotate(rotation, mx, my);
    Pt::new(position.x + r.x, position.y + r.y)
}

/// Resolve a local oriented-primitive angle to a board angle.
pub fn resolve_orientation(rotation: i64, side: Side, local_angle: i64) -> i64 {
    match side {
        Side::Front => normalize_angle(rotation + local_angle),
        Side::Back => normalize_angle(rotation + 180_000 - local_angle),
    }
}

/// Transform a ring of footprint-local points to board coordinates.
pub fn transform_ring(position: Pt, rotation: i64, side: Side, origin: Pt, ring: &[Pt]) -> Vec<Pt> {
    ring.iter()
        .map(|p| transform_point(position, rotation, side, origin, *p))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinal_rotation() {
        assert_eq!(rotate(90_000, 1000, 0), Pt::new(0, 1000));
        assert_eq!(rotate(180_000, 1000, 0), Pt::new(-1000, 0));
    }

    #[test]
    fn orientation_vectors() {
        assert_eq!(resolve_orientation(0, Side::Front, 90_000), 90_000);
        assert_eq!(resolve_orientation(0, Side::Back, 90_000), 90_000);
        assert_eq!(resolve_orientation(0, Side::Back, 0), 180_000);
    }
}
