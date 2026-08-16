//! Geometry primitives: resolved pad shapes and analytical bounds.
//!
//! All arithmetic is integer-only. Bounds use Q32 support functions with
//! outward (ceil) rounding so an odd dimension or half-micrometre extent is
//! never under-bounded.

use crate::transform::{cos_coef, sin_coef};
use crate::units::{Bounds, Point, Size};

/// The Q32 scale factor (must match `transform::Q`).
const Q: i128 = 1 << 32;

/// Integer ceiling division for non-negative numerators.
fn ceil_div(num: i128, den: i128) -> i64 {
    debug_assert!(num >= 0 && den > 0);
    ((num + den - 1) / den) as i64
}

/// A resolved pad shape, already transformed into board coordinates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedShape {
    Circle {
        center: Point,
        diameter_um: i64,
    },
    Rect {
        center: Point,
        size: Size,
        rotation_mdeg: i64,
    },
    RoundRect {
        center: Point,
        size: Size,
        radius_um: i64,
        rotation_mdeg: i64,
    },
    Oval {
        center: Point,
        size: Size,
        rotation_mdeg: i64,
    },
    /// Outer ring first, then hole rings (board coordinates).
    Polygon {
        rings: Vec<Vec<Point>>,
    },
}

impl ResolvedShape {
    /// The outward integer bounding box of this shape.
    pub fn bounds(&self) -> Bounds {
        match self {
            ResolvedShape::Circle {
                center,
                diameter_um,
            } => {
                let half = (diameter_um + 1) / 2;
                Bounds::centered(*center, half, half)
            }
            ResolvedShape::Rect {
                center,
                size,
                rotation_mdeg,
            } => {
                let (ex, ey) = support_rect(*rotation_mdeg, size.w_um, size.h_um);
                Bounds::centered(*center, ex, ey)
            }
            ResolvedShape::RoundRect {
                center,
                size,
                radius_um,
                rotation_mdeg,
            } => {
                let (ex, ey) = support_roundrect(*rotation_mdeg, size.w_um, size.h_um, *radius_um);
                Bounds::centered(*center, ex, ey)
            }
            ResolvedShape::Oval {
                center,
                size,
                rotation_mdeg,
            } => {
                let (ex, ey) = support_oval(*rotation_mdeg, size.w_um, size.h_um);
                Bounds::centered(*center, ex, ey)
            }
            ResolvedShape::Polygon { rings } => {
                let mut b = Bounds::empty();
                for ring in rings {
                    for p in ring {
                        b = b.union(&Bounds::from_point(*p));
                    }
                }
                b
            }
        }
    }
}

/// Rectangle support half-extents (outward-rounded).
fn support_rect(angle: i64, w: i64, h: i64) -> (i64, i64) {
    let c = cos_coef(angle).unsigned_abs() as i128;
    let s = sin_coef(angle).unsigned_abs() as i128;
    let den = 2 * Q;
    let ex = ceil_div(c * w as i128 + s * h as i128, den);
    let ey = ceil_div(s * w as i128 + c * h as i128, den);
    (ex, ey)
}

/// Roundrect support half-extents (outward-rounded).
fn support_roundrect(angle: i64, w: i64, h: i64, r: i64) -> (i64, i64) {
    let c = cos_coef(angle).unsigned_abs() as i128;
    let s = sin_coef(angle).unsigned_abs() as i128;
    let den = 2 * Q;
    // Inner rectangle doubled half-extents: (w - 2r), (h - 2r).
    let ix = w as i128 - 2 * r as i128;
    let iy = h as i128 - 2 * r as i128;
    let ex_inner = ceil_div(c * ix + s * iy, den);
    let ey_inner = ceil_div(s * ix + c * iy, den);
    (ex_inner + r, ey_inner + r)
}

/// Oval (capsule) support half-extents (outward-rounded).
fn support_oval(angle: i64, w: i64, h: i64) -> (i64, i64) {
    let c = cos_coef(angle).unsigned_abs() as i128;
    let s = sin_coef(angle).unsigned_abs() as i128;
    let den = 2 * Q;
    if w >= h {
        // Horizontal capsule: axis length (w - h), cap radius h.
        let ex = ceil_div(c * (w - h) as i128 + h as i128 * Q, den);
        let ey = ceil_div(s * (w - h) as i128 + h as i128 * Q, den);
        (ex, ey)
    } else {
        // Vertical capsule: axis length (h - w), cap radius w.
        let ex = ceil_div(s * (h - w) as i128 + w as i128 * Q, den);
        let ey = ceil_div(c * (h - w) as i128 + w as i128 * Q, den);
        (ex, ey)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundrect_pinned_vector() {
        // 1200 x 800, radius 200, angle 240000, center (8000,19000).
        let shape = ResolvedShape::RoundRect {
            center: Point::new(8000, 19000),
            size: Size::new(1200, 800),
            radius_um: 200,
            rotation_mdeg: 240_000,
        };
        assert_eq!(shape.bounds(), Bounds::new(7426, 18353, 8574, 19647));
    }

    #[test]
    fn odd_rect_pinned_vector() {
        // 1001 x 501 rectangle at 45000 centered at origin.
        let shape = ResolvedShape::Rect {
            center: Point::new(0, 0),
            size: Size::new(1001, 501),
            rotation_mdeg: 45_000,
        };
        assert_eq!(shape.bounds(), Bounds::new(-532, -532, 532, 532));
    }

    #[test]
    fn axis_aligned_shapes() {
        let rect = ResolvedShape::Rect {
            center: Point::new(10000, 20000),
            size: Size::new(1200, 800),
            rotation_mdeg: 0,
        };
        assert_eq!(rect.bounds(), Bounds::new(9400, 19600, 10600, 20400));

        let circle = ResolvedShape::Circle {
            center: Point::new(10000, 20000),
            diameter_um: 1000,
        };
        assert_eq!(circle.bounds(), Bounds::new(9500, 19500, 10500, 20500));

        let oval = ResolvedShape::Oval {
            center: Point::new(10000, 20000),
            size: Size::new(1600, 600),
            rotation_mdeg: 0,
        };
        assert_eq!(oval.bounds(), Bounds::new(9200, 19700, 10800, 20300));
    }
}
