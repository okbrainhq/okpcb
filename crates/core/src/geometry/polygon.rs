//! Polygon ring helpers: winding, area, bounds, and reversal.

use crate::units::{Bounds, Point};

/// Doubled signed area of a ring. Positive = counter-clockwise.
pub fn signed_area_doubled(ring: &[Point]) -> i128 {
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

/// The integer bounds of a ring (empty for fewer than one point).
pub fn ring_bounds(ring: &[Point]) -> Bounds {
    let mut b = Bounds::empty();
    for p in ring {
        b = b.union(&Bounds::from_point(*p));
    }
    b
}

/// The integer bounds of all rings in a polygon (empty if no points).
pub fn polygon_bounds(rings: &[Vec<Point>]) -> Bounds {
    let mut b = Bounds::empty();
    for ring in rings {
        b = b.union(&ring_bounds(ring));
    }
    b
}

/// Reverse a ring's vertex order (flips winding).
pub fn reverse(ring: &[Point]) -> Vec<Point> {
    ring.iter().rev().copied().collect()
}
