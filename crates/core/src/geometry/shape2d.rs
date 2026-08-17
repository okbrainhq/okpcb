//! Two-dimensional resolved shapes and copper geometry (Phase 5).
//!
//! Everything here is in **doubled micrometres**: points are `2 * um` and
//! widths/diameters/radii are `2 * um` as well, so odd widths, odd pad sizes,
//! and odd diameters never truncate. Distances between inflated bodies use the
//! exact `Frac` squared-distance primitives from [`super::engine`].

use crate::geometry::engine::{
    Disk, Frac, Rings, Segment, dist_sq, point_polygon_dist_sq, point_segment_dist_sq,
    polygon_polygon_dist_sq, segment_intersects_polygon, segment_segment_dist_sq,
};
use crate::transform::{self, ArcDirection};
use crate::units::Point;

/// A convex or polygonal "core" body, optionally inflated by a radius.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    Point(Point),
    Segment(Segment),
    Polygon(Rings),
}

/// A resolved two-dimensional shape: a body inflated by `radius` (doubled um).
///
/// A disk of diameter `d` has `radius = d` (its real radius is `d/2`); a
/// capsule of width `w` has `radius = w`. A round-rect with corner radius `r`
/// has `radius = 2*r`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape {
    pub body: Body,
    pub radius: i64,
}

impl Shape {
    pub fn disk(center: Point, diameter_um: i64) -> Self {
        Self {
            body: Body::Point(center),
            radius: diameter_um,
        }
    }

    pub fn capsule(a: Point, b: Point, width_um: i64) -> Self {
        Self {
            body: Body::Segment(Segment::new(a, b)),
            radius: width_um,
        }
    }

    pub fn rect(corners: [Point; 4]) -> Self {
        Self {
            body: Body::Polygon(vec![corners.to_vec()]),
            radius: 0,
        }
    }

    pub fn roundrect(inner: [Point; 4], corner_radius_um: i64) -> Self {
        Self {
            body: Body::Polygon(vec![inner.to_vec()]),
            radius: 2 * corner_radius_um,
        }
    }

    pub fn polygon(rings: Rings) -> Self {
        Self {
            body: Body::Polygon(rings),
            radius: 0,
        }
    }

    /// A single disk primitive (for round caps and via annuli).
    pub fn as_disk(&self) -> Option<Disk> {
        match &self.body {
            Body::Point(c) => Some(Disk {
                center: *c,
                diameter: self.radius,
            }),
            _ => None,
        }
    }
}

fn segment_polygon_dist_sq(s: &Segment, rings: &Rings) -> Frac {
    if segment_intersects_polygon(s.a, s.b, rings) {
        return Frac::integer(0);
    }
    let mut best: Option<Frac> = None;
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let f = segment_segment_dist_sq(s.a, s.b, ring[i], ring[(i + 1) % n]);
            best = Some(match best {
                None => f,
                Some(b) => b.min(f),
            });
        }
    }
    best.unwrap_or(Frac::integer(0))
}

/// The exact squared distance between two bodies (0 when they intersect).
fn body_dist_sq(a: &Body, b: &Body) -> Frac {
    match (a, b) {
        (Body::Point(p), Body::Point(q)) => Frac::integer(dist_sq(*p, *q)),
        (Body::Point(p), Body::Segment(s)) => point_segment_dist_sq(*p, s.a, s.b),
        (Body::Segment(s), Body::Point(p)) => point_segment_dist_sq(*p, s.a, s.b),
        (Body::Point(p), Body::Polygon(r)) => point_polygon_dist_sq(*p, r),
        (Body::Polygon(r), Body::Point(p)) => point_polygon_dist_sq(*p, r),
        (Body::Segment(s), Body::Segment(t)) => segment_segment_dist_sq(s.a, s.b, t.a, t.b),
        (Body::Segment(s), Body::Polygon(r)) => segment_polygon_dist_sq(s, r),
        (Body::Polygon(r), Body::Segment(s)) => segment_polygon_dist_sq(s, r),
        (Body::Polygon(x), Body::Polygon(y)) => polygon_polygon_dist_sq(x, y),
    }
}

/// Whether two shapes touch or overlap (closed-set material contact).
pub fn shapes_touch(a: &Shape, b: &Shape) -> bool {
    let d = body_dist_sq(&a.body, &b.body);
    let sum = a.radius as i128 + b.radius as i128;
    d.num <= d.den * sum * sum
}

/// Whether two shapes maintain at least `required_um` clearance.
pub fn shapes_clearance_ok(a: &Shape, b: &Shape, required_um: i64) -> bool {
    let d = body_dist_sq(&a.body, &b.body);
    let sum = a.radius as i128 + b.radius as i128 + required_um as i128;
    d.num >= d.den * sum * sum
}

/// The floored minimum distance in micrometres between two shapes (0 on
/// touch/overlap). Result is divided by 2 because engine distances are doubled.
pub fn shapes_distance_um(a: &Shape, b: &Shape) -> i64 {
    let d = body_dist_sq(&a.body, &b.body);
    let gap_engine = (d.floor_sqrt() - a.radius - b.radius).max(0);
    gap_engine / 2
}

/// The exact squared distance between two bodies (for advanced callers).
pub fn shapes_body_dist_sq(a: &Shape, b: &Shape) -> Frac {
    body_dist_sq(&a.body, &b.body)
}

/// Whether two shapes touch (a convenience alias).
pub fn touch(a: &Shape, b: &Shape) -> bool {
    shapes_touch(a, b)
}

/// Convert a wire point to a doubled point.
pub fn d2(x_um: i64, y_um: i64) -> Point {
    Point::new(2 * x_um, 2 * y_um)
}

/// Compute the four (doubled) corners of a rotated rectangle of size `w x h`
/// (original um) centered at `center` (doubled) with `orientation` (mdeg).
pub fn rect_corners(center: Point, w: i64, h: i64, orientation: i64) -> [Point; 4] {
    // Doubled half-extents are (w, h).
    let c0 = transform::rotate(orientation, -w, -h);
    let c1 = transform::rotate(orientation, w, -h);
    let c2 = transform::rotate(orientation, w, h);
    let c3 = transform::rotate(orientation, -w, h);
    [
        Point::new(center.x_um + c0.x_um, center.y_um + c0.y_um),
        Point::new(center.x_um + c1.x_um, center.y_um + c1.y_um),
        Point::new(center.x_um + c2.x_um, center.y_um + c2.y_um),
        Point::new(center.x_um + c3.x_um, center.y_um + c3.y_um),
    ]
}

/// An authored arc centerline (doubled coordinates).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArcGeom {
    pub center: Point,
    pub start: Point,
    pub end: Point,
    pub direction: ArcDirection,
    pub radius_sq: i128,
    /// The exact radius when `radius_sq` is a perfect square.
    pub radius: Option<i64>,
}

impl ArcGeom {
    pub fn new(center: Point, start: Point, end: Point, direction: ArcDirection) -> Self {
        let radius_sq = dist_sq(center, start);
        let radius = {
            let r = crate::geometry::engine::isqrt_i128(radius_sq);
            (r * r == radius_sq).then_some(r as i64)
        };
        Self {
            center,
            start,
            end,
            direction,
            radius_sq,
            radius,
        }
    }
}

/// The cross product of vectors `u` and `v` (i128).
fn cross(u: Point, v: Point) -> i128 {
    u.x_um as i128 * v.y_um as i128 - u.y_um as i128 * v.x_um as i128
}

/// Whether the direction `q` (relative to `center`) lies within the directed
/// sweep from `start` to `end` (angular membership only).
pub fn sweep_contains(
    center: Point,
    start: Point,
    end: Point,
    direction: ArcDirection,
    q: Point,
) -> bool {
    let s = Point::new(start.x_um - center.x_um, start.y_um - center.y_um);
    let e = Point::new(end.x_um - center.x_um, end.y_um - center.y_um);
    let v = Point::new(q.x_um - center.x_um, q.y_um - center.y_um);
    let se = cross(s, e);
    match direction {
        ArcDirection::CounterClockwise => {
            if se >= 0 {
                cross(s, v) >= 0 && cross(v, e) >= 0
            } else {
                cross(s, v) >= 0 || cross(v, e) >= 0
            }
        }
        ArcDirection::Clockwise => {
            if se <= 0 {
                cross(s, v) <= 0 && cross(v, e) <= 0
            } else {
                cross(s, v) <= 0 || cross(v, e) <= 0
            }
        }
    }
}

/// Whether the strokes of two concentric arcs touch (exact for integer radii).
pub fn concentric_arcs_touch(a: &ArcGeom, wa: i64, b: &ArcGeom, wb: i64) -> bool {
    if a.center != b.center {
        return false;
    }
    // Sweep overlap: an endpoint of one lies in the other's sweep, or vice versa.
    let sweeps_overlap = sweep_contains(a.center, a.start, a.end, a.direction, b.start)
        || sweep_contains(a.center, a.start, a.end, a.direction, b.end)
        || sweep_contains(b.center, b.start, b.end, b.direction, a.start)
        || sweep_contains(b.center, b.start, b.end, b.direction, a.end);
    if !sweeps_overlap {
        return false;
    }
    // Radial interval overlap: [R - w, R + w] in doubled units (the stroke
    // half-width is exactly `w` in doubled coordinates).
    let (Some(ra), Some(rb)) = (a.radius, b.radius) else {
        return false;
    };
    let (lo_a, hi_a) = (ra - wa, ra + wa);
    let (lo_b, hi_b) = (rb - wb, rb + wb);
    lo_a <= hi_b && lo_b <= hi_a
}

/// Flatten an arc centerline into a polyline of doubled points (excluding the
/// start, including the end). Uses Q32 rotation with a 5-degree step.
pub fn flatten_arc_points(arc: &ArcGeom) -> Vec<Point> {
    let mut out = Vec::new();
    let start_vec = Point::new(
        arc.start.x_um - arc.center.x_um,
        arc.start.y_um - arc.center.y_um,
    );
    let step = 5000i64;
    let mut angle = step;
    for _ in 0..72 {
        let v = transform::rotate(angle, start_vec.x_um, start_vec.y_um);
        let p = Point::new(arc.center.x_um + v.x_um, arc.center.y_um + v.y_um);
        if p == arc.end {
            break;
        }
        if !sweep_contains(arc.center, arc.start, arc.end, arc.direction, p) {
            break;
        }
        out.push(p);
        angle += step;
        if angle >= 360_000 {
            break;
        }
    }
    out.push(arc.end);
    out
}
