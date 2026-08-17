//! Copper polygon (zone boundary / region) validation and winding normalization.

use okpcb_contracts::wire::{PointUm, RingUm};

use crate::circuit::operations::OpFailure;
use crate::geometry::engine::{dist_sq, point_in_ring_exclusive, segments_intersect};
use crate::geometry::shape2d::d2;
use crate::units::Point;

fn fail(path: &str, message: impl Into<String>) -> OpFailure {
    OpFailure {
        path: path.to_string(),
        message: message.into(),
    }
}

/// Convert a wire ring into doubled points.
fn doubled(ring: &[PointUm]) -> Vec<Point> {
    ring.iter().map(|p| d2(p.x_um, p.y_um)).collect()
}

/// Validate and normalize a polygon (outer ring + hole rings).
///
/// - At least one ring; each ring has >= 3 distinct points; no repeated closing
///   point; no zero-length edge; no self-crossing/touch/duplicate edge/zero area.
/// - Holes strictly inside the outer ring, mutually non-touching/non-nesting.
/// - Winding is normalized (outer CCW, holes CW); vertex order is preserved
///   apart from the required reversal.
pub fn normalize_polygon(rings: &[RingUm], base_path: &str) -> Result<Vec<RingUm>, OpFailure> {
    if rings.is_empty() {
        return Err(fail(base_path, "polygon must have at least one ring"));
    }

    let mut normalized: Vec<RingUm> = Vec::with_capacity(rings.len());
    for (i, ring) in rings.iter().enumerate() {
        let path = format!("{base_path}/rings/{i}");
        let pts = doubled(ring);

        if ring.len() < 3 {
            return Err(fail(&path, "ring must have at least three points"));
        }
        // No repeated closing point.
        if ring.first() == ring.last() {
            return Err(fail(&path, "closing point must not be repeated"));
        }
        // Distinct points and no zero-length edges.
        for (j, p) in pts.iter().enumerate() {
            let q = pts[(j + 1) % pts.len()];
            if *p == q {
                return Err(fail(
                    &format!("{path}/{j}"),
                    "zero-length edge or repeated vertex",
                ));
            }
        }
        // No self-intersection / self-touch.
        if has_self_intersection(&pts) {
            return Err(fail(&path, "ring self-intersects or self-touches"));
        }
        // Non-zero area.
        if signed_area_doubled(&pts) == 0 {
            return Err(fail(&path, "ring has zero area"));
        }

        let is_outer = i == 0;
        let ccw = signed_area_doubled(&pts) > 0;
        let want_ccw = is_outer;
        let out: RingUm = if ccw == want_ccw {
            ring.clone()
        } else {
            // Reverse winding while preserving the first vertex.
            let mut rev = Vec::with_capacity(ring.len());
            rev.push(ring[0]);
            rev.extend(ring[1..].iter().rev().cloned());
            rev
        };
        normalized.push(out);
    }

    // Hole containment (strictly inside outer; no hole touches/overlaps/nests).
    let outer = doubled(&normalized[0]);
    for (i, hole) in normalized.iter().enumerate().skip(1) {
        let hp = doubled(hole);
        for p in &hp {
            if !point_in_ring_exclusive(*p, &outer) {
                return Err(fail(
                    &format!("{base_path}/rings/{i}"),
                    "hole is not strictly inside the outer ring",
                ));
            }
        }
        if rings_intersect(&outer, &hp) {
            return Err(fail(
                &format!("{base_path}/rings/{i}"),
                "hole touches the outer ring",
            ));
        }
    }
    for i in 1..normalized.len() {
        for j in (i + 1)..normalized.len() {
            let a = doubled(&normalized[i]);
            let b = doubled(&normalized[j]);
            if rings_intersect(&a, &b) {
                return Err(fail(
                    &format!("{base_path}/rings"),
                    "holes overlap or touch",
                ));
            }
            if point_in_ring_exclusive(a[0], &b) || point_in_ring_exclusive(b[0], &a) {
                return Err(fail(&format!("{base_path}/rings"), "holes must not nest"));
            }
        }
    }

    Ok(normalized)
}

/// Doubled signed area of a ring (positive = counter-clockwise).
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

/// Whether a ring self-intersects (ignoring adjacent shared vertices).
fn has_self_intersection(pts: &[Point]) -> bool {
    let n = pts.len();
    if n < 4 {
        return false;
    }
    for i in 0..n {
        let a1 = pts[i];
        let a2 = pts[(i + 1) % n];
        for j in (i + 1)..n {
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            let b1 = pts[j];
            let b2 = pts[(j + 1) % n];
            if segments_intersect(a1, a2, b1, b2) {
                return true;
            }
        }
    }
    false
}

/// Whether two closed rings share any edge intersection.
fn rings_intersect(a: &[Point], b: &[Point]) -> bool {
    let na = a.len();
    let nb = b.len();
    for i in 0..na {
        let a1 = a[i];
        let a2 = a[(i + 1) % na];
        for j in 0..nb {
            if segments_intersect(a1, a2, b[j], b[(j + 1) % nb]) {
                return true;
            }
        }
    }
    false
}

/// Compute the squared radius of an arc around `center` from `from`.
pub fn arc_radius_sq(from: Point, center: Point) -> i128 {
    dist_sq(from, center)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: i64, y: i64) -> PointUm {
        PointUm { x_um: x, y_um: y }
    }

    #[test]
    fn normalizes_ccw_outer_and_cw_hole() {
        let rings = vec![
            vec![pt(0, 0), pt(0, 10), pt(10, 10), pt(10, 0)], // CW outer
            vec![pt(4, 4), pt(6, 4), pt(6, 6), pt(4, 6)],     // CCW hole
        ];
        let out = normalize_polygon(&rings, "").expect("ok");
        assert_eq!(out[0], vec![pt(0, 0), pt(10, 0), pt(10, 10), pt(0, 10)]);
        assert_eq!(out[1], vec![pt(4, 4), pt(4, 6), pt(6, 6), pt(6, 4)]);
    }

    #[test]
    fn rejects_self_intersecting_ring() {
        let rings = vec![vec![pt(0, 0), pt(10, 10), pt(10, 0), pt(0, 10)]];
        assert!(normalize_polygon(&rings, "").is_err());
    }
}
