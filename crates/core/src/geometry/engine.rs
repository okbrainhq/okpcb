//! Exact integer geometry predicates and distances.
//!
//! All coordinates in this module are in **doubled micrometres** (`2 * um`),
//! while widths/diameters remain in original micrometres. This makes half-width
//! and half-diameter quantities exact integers, so odd widths, odd pad sizes,
//! and odd diameters never truncate. Squared distances are exact rationals
//! (`Frac`) so tangency, one-micrometre gaps, and clearance legality are decided
//! analytically with `i128` intermediates — never with floats.

use crate::units::Point;

pub type Ring = Vec<Point>;
pub type Rings = Vec<Ring>;

/// A directed (undirected here) segment in doubled micrometres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Segment {
    pub a: Point,
    pub b: Point,
}

impl Segment {
    pub fn new(a: Point, b: Point) -> Self {
        Self { a, b }
    }
}

/// A disk given by its center (doubled) and diameter (original um).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disk {
    pub center: Point,
    pub diameter: i64,
}

/// A capsule: a segment thickened to `width` (original um). In doubled
/// coordinates its half-width is exactly `width`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capsule {
    pub a: Point,
    pub b: Point,
    pub width: i64,
}

/// An exact non-negative rational squared distance (`num / den`, `den > 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frac {
    pub num: i128,
    pub den: i128,
}

impl Frac {
    pub fn integer(v: i128) -> Self {
        Self { num: v, den: 1 }
    }

    /// `self == 0` (touch/overlap).
    pub fn is_zero(&self) -> bool {
        self.num == 0
    }

    /// `sqrt(self) >= t` exactly (both sides non-negative).
    pub fn dist_ge(&self, t: i64) -> bool {
        let t = t as i128;
        self.num >= self.den * t * t
    }

    /// `sqrt(self) <= t` exactly.
    pub fn dist_le(&self, t: i64) -> bool {
        let t = t as i128;
        self.num <= self.den * t * t
    }

    /// The minimum of two fractions.
    pub fn min(self, other: Frac) -> Frac {
        // self < other iff num/den < o.num/o.den iff num*o.den < o.num*den
        if self.num * other.den <= other.num * self.den {
            self
        } else {
            other
        }
    }

    /// `floor(sqrt(self))` as an `i64`.
    pub fn floor_sqrt(&self) -> i64 {
        floor_sqrt_frac(self.num, self.den)
    }
}

/// The signed cross product of `(b - a)` and `(c - a)`.
pub fn orient(a: Point, b: Point, c: Point) -> i128 {
    let abx = b.x_um as i128 - a.x_um as i128;
    let aby = b.y_um as i128 - a.y_um as i128;
    let acx = c.x_um as i128 - a.x_um as i128;
    let acy = c.y_um as i128 - a.y_um as i128;
    abx * acy - aby * acx
}

/// Squared Euclidean distance between two (doubled) points.
pub fn dist_sq(a: Point, b: Point) -> i128 {
    let dx = a.x_um as i128 - b.x_um as i128;
    let dy = a.y_um as i128 - b.y_um as i128;
    dx * dx + dy * dy
}

/// Whether `p` lies on the closed segment `[a, b]`.
pub fn point_on_segment(a: Point, b: Point, p: Point) -> bool {
    if orient(a, b, p) != 0 {
        return false;
    }
    p.x_um >= a.x_um.min(b.x_um)
        && p.x_um <= a.x_um.max(b.x_um)
        && p.y_um >= a.y_um.min(b.y_um)
        && p.y_um <= a.y_um.max(b.y_um)
}

/// Whether two closed segments intersect (proper crossing, endpoint touch, or
/// collinear overlap).
pub fn segments_intersect(a: Point, b: Point, c: Point, d: Point) -> bool {
    let d1 = orient(c, d, a);
    let d2 = orient(c, d, b);
    let d3 = orient(a, b, c);
    let d4 = orient(a, b, d);
    if ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0)) {
        return true;
    }
    (d1 == 0 && point_on_segment(c, d, a))
        || (d2 == 0 && point_on_segment(c, d, b))
        || (d3 == 0 && point_on_segment(a, b, c))
        || (d4 == 0 && point_on_segment(a, b, d))
}

/// The exact squared distance from `p` to the segment `[a, b]`, as a fraction.
pub fn point_segment_dist_sq(p: Point, a: Point, b: Point) -> Frac {
    let abx = b.x_um as i128 - a.x_um as i128;
    let aby = b.y_um as i128 - a.y_um as i128;
    let apx = p.x_um as i128 - a.x_um as i128;
    let apy = p.y_um as i128 - a.y_um as i128;
    let ab2 = abx * abx + aby * aby;
    if ab2 == 0 {
        return Frac::integer(dist_sq(p, a));
    }
    let t = apx * abx + apy * aby;
    if t <= 0 {
        return Frac::integer(dist_sq(p, a));
    }
    if t >= ab2 {
        return Frac::integer(dist_sq(p, b));
    }
    // Projection falls strictly inside: |ap|^2 - t^2/ab2.
    let ap2 = apx * apx + apy * apy;
    Frac {
        num: ap2 * ab2 - t * t,
        den: ab2,
    }
}

/// The exact squared distance between two segments, as a fraction.
///
/// The minimum is attained at an endpoint pair or an endpoint-to-interior pair,
/// or the segments intersect (distance 0). Interior-to-interior minima only
/// arise for parallel segments, where an endpoint of the shorter segment
/// projects into the longer and is captured by the endpoint-to-segment cases.
pub fn segment_segment_dist_sq(a: Point, b: Point, c: Point, d: Point) -> Frac {
    if segments_intersect(a, b, c, d) {
        return Frac::integer(0);
    }
    point_segment_dist_sq(a, c, d)
        .min(point_segment_dist_sq(b, c, d))
        .min(point_segment_dist_sq(c, a, b))
        .min(point_segment_dist_sq(d, a, b))
}

/// Ray-casting test: is `p` strictly inside `ring` (boundary excluded)?
pub fn point_in_ring_exclusive(p: Point, ring: &[Point]) -> bool {
    let n = ring.len();
    if n < 3 {
        return false;
    }
    if point_on_ring_boundary(p, ring) {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let pi = ring[i];
        let pj = ring[j];
        if (pi.y_um > p.y_um) != (pj.y_um > p.y_um) {
            let x_int = (pj.x_um as i128 - pi.x_um as i128) * (p.y_um as i128 - pi.y_um as i128)
                / (pj.y_um as i128 - pi.y_um as i128)
                + pi.x_um as i128;
            if (p.x_um as i128) < x_int {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

/// Whether `p` lies on the boundary of `ring`.
pub fn point_on_ring_boundary(p: Point, ring: &[Point]) -> bool {
    let n = ring.len();
    for i in 0..n {
        if point_on_segment(ring[i], ring[(i + 1) % n], p) {
            return true;
        }
    }
    false
}

/// Whether `p` is inside-or-on `ring`.
pub fn point_in_ring(p: Point, ring: &[Point]) -> bool {
    point_in_ring_exclusive(p, ring) || point_on_ring_boundary(p, ring)
}

/// Whether `p` is inside-or-on the outer ring and **not strictly inside** any
/// hole (a point on a hole boundary is material).
pub fn point_in_polygon(p: Point, rings: &Rings) -> bool {
    let Some(outer) = rings.first() else {
        return false;
    };
    if !point_in_ring(p, outer) {
        return false;
    }
    for hole in &rings[1..] {
        if point_in_ring_exclusive(p, hole) {
            return false;
        }
    }
    true
}

/// Whether the segment intersects the polygon material (closed).
pub fn segment_intersects_polygon(a: Point, b: Point, rings: &Rings) -> bool {
    if point_in_polygon(a, rings) || point_in_polygon(b, rings) {
        return true;
    }
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let c = ring[i];
            let d = ring[(i + 1) % n];
            let d1 = orient(c, d, a);
            let d2 = orient(c, d, b);
            let d3 = orient(a, b, c);
            let d4 = orient(a, b, d);
            if ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0))
                && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0))
            {
                return true;
            }
        }
    }
    false
}

/// The exact squared distance from `p` to the polygon (0 when inside).
pub fn point_polygon_dist_sq(p: Point, rings: &Rings) -> Frac {
    if point_in_polygon(p, rings) {
        return Frac::integer(0);
    }
    let mut best: Option<Frac> = None;
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let f = point_segment_dist_sq(p, ring[i], ring[(i + 1) % n]);
            best = Some(match best {
                None => f,
                Some(b) => b.min(f),
            });
        }
    }
    best.unwrap_or(Frac::integer(0))
}

/// Whether the disk (center, diameter) touches/overlaps the polygon material.
pub fn disk_intersects_polygon(center: Point, diameter: i64, rings: &Rings) -> bool {
    if point_in_polygon(center, rings) {
        return true;
    }
    // min point-polygon distance <= diameter/2  <=>  4 * d^2 <= diameter^2
    let d = diameter as i128;
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let f = point_segment_dist_sq(center, ring[i], ring[(i + 1) % n]);
            if 4 * f.num <= f.den * d * d {
                return true;
            }
        }
    }
    false
}

/// Whether two polygons touch or overlap (closed-set material).
pub fn polygon_intersects_polygon(a: &Rings, b: &Rings) -> bool {
    for ring in a {
        for &p in ring {
            if point_in_polygon(p, b) {
                return true;
            }
        }
    }
    for ring in b {
        for &p in ring {
            if point_in_polygon(p, a) {
                return true;
            }
        }
    }
    for ra in a {
        let na = ra.len();
        for i in 0..na {
            let a1 = ra[i];
            let a2 = ra[(i + 1) % na];
            for rb in b {
                let nb = rb.len();
                for j in 0..nb {
                    let b1 = rb[j];
                    let b2 = rb[(j + 1) % nb];
                    if segments_intersect(a1, a2, b1, b2) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// The exact squared distance between two disjoint polygons (0 when they touch
/// or overlap).
pub fn polygon_polygon_dist_sq(a: &Rings, b: &Rings) -> Frac {
    if polygon_intersects_polygon(a, b) {
        return Frac::integer(0);
    }
    let mut best: Option<Frac> = None;
    for ra in a {
        let na = ra.len();
        for i in 0..na {
            let a1 = ra[i];
            let a2 = ra[(i + 1) % na];
            for rb in b {
                let nb = rb.len();
                for j in 0..nb {
                    let f = segment_segment_dist_sq(a1, a2, rb[j], rb[(j + 1) % nb]);
                    best = Some(match best {
                        None => f,
                        Some(b) => b.min(f),
                    });
                }
            }
        }
    }
    best.unwrap_or(Frac::integer(0))
}

/// Floor of the exact square root of `num / den` (both positive).
pub fn floor_sqrt_frac(num: i128, den: i128) -> i64 {
    debug_assert!(num >= 0 && den > 0);
    if num == 0 {
        return 0;
    }
    let mut k = isqrt_i128(num / den);
    // Adjust upward while (k+1)^2 * den <= num.
    loop {
        let kp1 = k + 1;
        if kp1 * kp1 * den <= num {
            k = kp1;
        } else {
            break;
        }
    }
    k as i64
}

/// Integer floor square root of a non-negative `i128`.
pub fn isqrt_i128(n: i128) -> i128 {
    debug_assert!(n >= 0);
    if n < 2 {
        return n;
    }
    // Newton iteration on i128, seeded by the number of bits.
    let bits = 128 - n.leading_zeros() as i128;
    let mut x = 1i128 << ((bits + 1) / 2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// The midpoint of a witness pair, rounded half-away-from-zero in doubled units.
pub fn witness_midpoint(a: Point, b: Point) -> Point {
    // (a + b) rounded half away from zero; work on i128.
    let sx = a.x_um as i128 + b.x_um as i128;
    let sy = a.y_um as i128 + b.y_um as i128;
    Point::new(round_half_away(sx, 2), round_half_away(sy, 2))
}

/// Round `n / d` half-away-from-zero.
pub fn round_half_away(n: i128, d: i128) -> i64 {
    let sign = if n < 0 { -1 } else { 1 };
    let n = n.abs();
    (sign * ((2 * n + d) / (2 * d))) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: i64, y: i64) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn segment_segment_intersect_and_touch() {
        assert!(segments_intersect(pt(0, 0), pt(10, 0), pt(5, -5), pt(5, 5)));
        assert!(segments_intersect(
            pt(0, 0),
            pt(10, 0),
            pt(10, 0),
            pt(20, 0)
        ));
        assert!(!segments_intersect(
            pt(0, 0),
            pt(10, 0),
            pt(0, 5),
            pt(10, 5)
        ));
    }

    #[test]
    fn point_segment_distance_frac() {
        let f = point_segment_dist_sq(pt(5, 5), pt(0, 0), pt(10, 0));
        assert_eq!(f.floor_sqrt(), 5);
        // Oblique: p=(1,1), segment (0,0)-(10,0) -> dist 1
        let f = point_segment_dist_sq(pt(1, 1), pt(0, 0), pt(10, 0));
        assert_eq!(f.floor_sqrt(), 1);
    }

    #[test]
    fn segment_segment_distance_parallel() {
        let f = segment_segment_dist_sq(pt(0, 0), pt(10, 0), pt(0, 5), pt(10, 5));
        assert_eq!(f.floor_sqrt(), 5);
    }

    #[test]
    fn segment_segment_distance_skew() {
        let f = segment_segment_dist_sq(pt(0, 0), pt(10, 0), pt(0, 5), pt(10, 3));
        assert_eq!(f.floor_sqrt(), 3);
    }

    #[test]
    fn point_in_polygon_with_hole() {
        let rings: Rings = vec![
            vec![pt(0, 0), pt(10, 0), pt(10, 10), pt(0, 10)],
            vec![pt(4, 4), pt(6, 4), pt(6, 6), pt(4, 6)],
        ];
        assert!(point_in_polygon(pt(1, 1), &rings));
        assert!(!point_in_polygon(pt(5, 5), &rings)); // strictly inside hole
        assert!(point_in_polygon(pt(4, 4), &rings)); // on hole boundary -> material
    }

    #[test]
    fn isqrt_exact() {
        assert_eq!(isqrt_i128(0), 0);
        assert_eq!(isqrt_i128(1), 1);
        assert_eq!(isqrt_i128(25), 5);
        assert_eq!(isqrt_i128(26), 5);
        assert_eq!(isqrt_i128(1_000_000), 1_000);
    }
}
