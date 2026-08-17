//! Checker-owned integer geometry (plan §11.5/§12.4).
//!
//! Independent of `okpcb-core`. Predicates use exact `i128` arithmetic; no
//! floating point participates in overlap, containment, or distance decisions.

use crate::transform::Pt;

/// Doubled signed area of a ring (positive = counter-clockwise).
pub fn signed_area_doubled(ring: &[Pt]) -> i128 {
    if ring.len() < 3 {
        return 0;
    }
    let mut sum = 0i128;
    for (i, p) in ring.iter().enumerate() {
        let q = ring[(i + 1) % ring.len()];
        sum += (p.x as i128) * (q.y as i128) - (q.x as i128) * (p.y as i128);
    }
    sum
}

/// Whether a ring is counter-clockwise.
pub fn is_ccw(ring: &[Pt]) -> bool {
    signed_area_doubled(ring) > 0
}

fn orient(a: Pt, b: Pt, c: Pt) -> i128 {
    let abx = b.x as i128 - a.x as i128;
    let aby = b.y as i128 - a.y as i128;
    let acx = c.x as i128 - a.x as i128;
    let acy = c.y as i128 - a.y as i128;
    abx * acy - aby * acx
}

fn on_segment(a: Pt, b: Pt, p: Pt) -> bool {
    p.x >= a.x.min(b.x) && p.x <= a.x.max(b.x) && p.y >= a.y.min(b.y) && p.y <= a.y.max(b.y)
}

/// Whether two closed segments intersect (proper crossing or endpoint touch).
pub fn segments_intersect(a: Pt, b: Pt, c: Pt, d: Pt) -> bool {
    let d1 = orient(c, d, a);
    let d2 = orient(c, d, b);
    let d3 = orient(a, b, c);
    let d4 = orient(a, b, d);
    if ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0)) {
        return true;
    }
    (d1 == 0 && on_segment(c, d, a))
        || (d2 == 0 && on_segment(c, d, b))
        || (d3 == 0 && on_segment(a, b, c))
        || (d4 == 0 && on_segment(a, b, d))
}

/// Whether `p` lies on the boundary of `ring`.
pub fn point_on_ring_boundary(p: Pt, ring: &[Pt]) -> bool {
    let n = ring.len();
    for i in 0..n {
        if orient(ring[i], ring[(i + 1) % n], p) == 0 && on_segment(ring[i], ring[(i + 1) % n], p) {
            return true;
        }
    }
    false
}

/// Whether `p` is strictly inside `ring` (boundary excluded).
pub fn point_in_ring_exclusive(p: Pt, ring: &[Pt]) -> bool {
    let n = ring.len();
    if n < 3 || point_on_ring_boundary(p, ring) {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let pi = ring[i];
        let pj = ring[j];
        if (pi.y > p.y) != (pj.y > p.y) {
            let x_int = (pj.x as i128 - pi.x as i128) * (p.y as i128 - pi.y as i128)
                / (pj.y as i128 - pi.y as i128)
                + pi.x as i128;
            if (p.x as i128) < x_int {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

/// Whether `p` is inside-or-on `ring`.
pub fn point_in_ring(p: Pt, ring: &[Pt]) -> bool {
    point_in_ring_exclusive(p, ring) || point_on_ring_boundary(p, ring)
}

/// Whether `p` is inside the polygon material (outer minus holes, closed set).
pub fn point_in_polygon(p: Pt, rings: &[Vec<Pt>]) -> bool {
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

/// Squared distance from `p` to segment `[a, b]` (exact).
pub fn point_segment_dist_sq(p: Pt, a: Pt, b: Pt) -> i128 {
    let abx = b.x as i128 - a.x as i128;
    let aby = b.y as i128 - a.y as i128;
    let apx = p.x as i128 - a.x as i128;
    let apy = p.y as i128 - a.y as i128;
    let ab2 = abx * abx + aby * aby;
    if ab2 == 0 {
        let dx = p.x as i128 - a.x as i128;
        let dy = p.y as i128 - a.y as i128;
        return dx * dx + dy * dy;
    }
    let t = apx * abx + apy * aby;
    if t <= 0 {
        return apx * apx + apy * apy;
    }
    if t >= ab2 {
        let dx = p.x as i128 - b.x as i128;
        let dy = p.y as i128 - b.y as i128;
        return dx * dx + dy * dy;
    }
    let ap2 = apx * apx + apy * apy;
    ap2 * ab2 - t * t
}

/// The minimum distance (squared) from point to polygon material.
pub fn point_polygon_dist_sq(p: Pt, rings: &[Vec<Pt>]) -> i128 {
    if point_in_polygon(p, rings) {
        return 0;
    }
    let mut best = i128::MAX;
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let d = point_segment_dist_sq(p, ring[i], ring[(i + 1) % n]);
            best = best.min(d);
        }
    }
    if best == i128::MAX { 0 } else { best }
}

/// Whether a disk (center, radius) touches/overlaps polygon material.
pub fn disk_intersects_polygon(center: Pt, radius: i64, rings: &[Vec<Pt>]) -> bool {
    if point_in_polygon(center, rings) {
        return true;
    }
    let r = radius as i128;
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let d = point_segment_dist_sq(center, ring[i], ring[(i + 1) % n]);
            if d <= r * r {
                return true;
            }
        }
    }
    false
}

/// Whether two polygons touch/overlap (closed set).
pub fn polygons_overlap(a: &[Vec<Pt>], b: &[Vec<Pt>]) -> bool {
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
            for rb in b {
                let nb = rb.len();
                for j in 0..nb {
                    if segments_intersect(ra[i], ra[(i + 1) % na], rb[j], rb[(j + 1) % nb]) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// The axis-aligned bounding box of a ring.
pub fn ring_bounds(ring: &[Pt]) -> (i64, i64, i64, i64) {
    let mut minx = i64::MAX;
    let mut miny = i64::MAX;
    let mut maxx = i64::MIN;
    let mut maxy = i64::MIN;
    for p in ring {
        minx = minx.min(p.x);
        miny = miny.min(p.y);
        maxx = maxx.max(p.x);
        maxy = maxy.max(p.y);
    }
    (minx, miny, maxx, maxy)
}

/// Whether two bounding boxes overlap.
pub fn bounds_overlap(a: (i64, i64, i64, i64), b: (i64, i64, i64, i64)) -> bool {
    a.0 <= b.2 && b.0 <= a.2 && a.1 <= b.3 && b.1 <= a.3
}
