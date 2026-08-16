//! Board outline validation, winding normalization, bounds, and area (plan §7.1,
//! §8.1).

use std::collections::BTreeSet;

use okpcb_contracts::wire::{
    ArcDirection, BoardOutline, LineOrArcSegment, OutlineContour, PointUm,
};

use crate::geometry::polygon::{is_ccw, signed_area_doubled};
use crate::units::{Bounds, Point};

/// A structured outline validation/normalization failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineError {
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

fn err(code: &'static str, path: &str, message: impl Into<String>) -> OutlineError {
    OutlineError {
        code,
        path: path.to_string(),
        message: message.into(),
    }
}

fn pt(p: &PointUm) -> Point {
    Point::new(p.x_um, p.y_um)
}

fn segment_to(s: &LineOrArcSegment) -> PointUm {
    match s {
        LineOrArcSegment::Line { to } => *to,
        LineOrArcSegment::Arc { to, .. } => *to,
    }
}

/// The squared distance between two points.
fn squared_dist(a: Point, b: Point) -> i128 {
    let dx = (a.x_um as i128) - (b.x_um as i128);
    let dy = (a.y_um as i128) - (b.y_um as i128);
    dx * dx + dy * dy
}

/// Compute the directed sweep angle (mdeg, in [-180000, 180000)) of an arc from
/// its start vector to its end vector around `center`.
fn arc_sweep_mdeg(from: Point, to: Point, center: Point, direction: &ArcDirection) -> i64 {
    let start = (
        (from.x_um - center.x_um) as f64,
        (from.y_um - center.y_um) as f64,
    );
    let end = (
        (to.x_um - center.x_um) as f64,
        (to.y_um - center.y_um) as f64,
    );
    let a0 = start.1.atan2(start.0);
    let a1 = end.1.atan2(end.0);
    let mut delta = (a1 - a0).to_degrees();
    match direction {
        ArcDirection::Ccw => {
            if delta < 0.0 {
                delta += 360.0;
            }
        }
        ArcDirection::Cw => {
            if delta > 0.0 {
                delta -= 360.0;
            }
        }
    }
    (delta * 1000.0).round() as i64
}

/// Flatten an arc into a polyline of `steps` intermediate points plus the exact
/// start and end points.
fn flatten_arc(
    from: Point,
    to: Point,
    center: Point,
    direction: &ArcDirection,
    steps: usize,
) -> Vec<Point> {
    let radius = (((from.x_um - center.x_um) as f64).powi(2)
        + ((from.y_um - center.y_um) as f64).powi(2))
    .sqrt();
    let start_angle = ((from.y_um - center.y_um) as f64).atan2((from.x_um - center.x_um) as f64);
    let end_angle = ((to.y_um - center.y_um) as f64).atan2((to.x_um - center.x_um) as f64);
    let sweep = match direction {
        ArcDirection::Ccw => {
            let mut d = end_angle - start_angle;
            if d < 0.0 {
                d += std::f64::consts::TAU;
            }
            d
        }
        ArcDirection::Cw => {
            let mut d = start_angle - end_angle;
            if d < 0.0 {
                d += std::f64::consts::TAU;
            }
            -d
        }
    };
    let mut out = vec![from];
    for i in 1..steps {
        let t = i as f64 / steps as f64;
        let a = start_angle + sweep * t;
        out.push(Point::new(
            (center.x_um as f64 + radius * a.cos()).round() as i64,
            (center.y_um as f64 + radius * a.sin()).round() as i64,
        ));
    }
    out.push(to);
    out
}

/// Flatten a contour into a closed polygon (the start point is not repeated at
/// the end).
pub fn flatten_contour(c: &OutlineContour) -> Vec<Point> {
    let mut pts = vec![pt(&c.start)];
    let mut current = pt(&c.start);
    for seg in &c.segments {
        match seg {
            LineOrArcSegment::Line { to } => {
                current = pt(to);
                pts.push(current);
            }
            LineOrArcSegment::Arc {
                to,
                center,
                direction,
            } => {
                let to_p = pt(to);
                let center_p = pt(center);
                let sweep = arc_sweep_mdeg(current, to_p, center_p, direction).unsigned_abs();
                let steps = ((sweep as f64 / 5000.0).ceil() as usize).clamp(1, 256);
                let mut arc_pts = flatten_arc(current, to_p, center_p, direction, steps);
                // Drop the first point (== current) and keep the rest.
                arc_pts.remove(0);
                pts.extend(arc_pts);
                current = to_p;
            }
        }
    }
    // The closing segment ends at the start point; drop the duplicated closing
    // vertex so the polygon does not repeat its first point.
    if pts.len() > 1 && pts.last() == pts.first() {
        pts.pop();
    }
    pts
}

/// Validate a single contour's geometric preconditions.
fn validate_contour(c: &OutlineContour, path: &str) -> Result<(), OutlineError> {
    if c.segments.is_empty() {
        return Err(err(
            "OUTLINE_EMPTY_CONTOUR",
            path,
            "contour has no segments",
        ));
    }
    let last = segment_to(c.segments.last().expect("non-empty"));
    if last != c.start {
        return Err(err(
            "OUTLINE_NOT_CLOSED",
            path,
            "final segment does not close onto the start point",
        ));
    }

    let mut current = pt(&c.start);
    for (i, seg) in c.segments.iter().enumerate() {
        match seg {
            LineOrArcSegment::Line { to } => {
                let to_p = pt(to);
                if to_p == current {
                    return Err(err(
                        "OUTLINE_ZERO_LENGTH",
                        &format!("{path}/segments/{i}"),
                        "line segment has zero length",
                    ));
                }
                current = to_p;
            }
            LineOrArcSegment::Arc {
                to,
                center,
                direction,
            } => {
                let to_p = pt(to);
                let center_p = pt(center);
                if to_p == current {
                    return Err(err(
                        "OUTLINE_ARC_DEGENERATE",
                        &format!("{path}/segments/{i}"),
                        "arc has identical start and end points",
                    ));
                }
                if squared_dist(current, center_p) != squared_dist(to_p, center_p) {
                    return Err(err(
                        "OUTLINE_ARC_RADII",
                        &format!("{path}/segments/{i}"),
                        "arc endpoints have unequal squared radii from center",
                    ));
                }
                // Reject a zero-radius arc.
                if current == center_p {
                    return Err(err(
                        "OUTLINE_ARC_DEGENERATE",
                        &format!("{path}/segments/{i}"),
                        "arc has zero radius",
                    ));
                }
                let _ = direction;
                current = to_p;
            }
        }
    }
    Ok(())
}

/// Detect a self-intersection (or self-touch) among the flattened segments of a
/// contour, ignoring adjacent shared endpoints.
fn has_self_intersection(pts: &[Point]) -> bool {
    // Points include the implicit closing edge back to pts[0]; build edges.
    let n = pts.len();
    if n < 3 {
        return false;
    }
    // edges[i] = (pts[i], pts[(i+1)%n])
    for i in 0..n {
        let a1 = pts[i];
        let a2 = pts[(i + 1) % n];
        for j in (i + 1)..n {
            // Skip adjacent edges (share a vertex).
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

/// Orientation predicate for three points (> 0 counter-clockwise).
fn orient(a: Point, b: Point, c: Point) -> i128 {
    let abx = (b.x_um as i128) - (a.x_um as i128);
    let aby = (b.y_um as i128) - (a.y_um as i128);
    let acx = (c.x_um as i128) - (a.x_um as i128);
    let acy = (c.y_um as i128) - (a.y_um as i128);
    abx * acy - aby * acx
}

fn on_segment(a: Point, b: Point, p: Point) -> bool {
    p.x_um >= a.x_um.min(b.x_um)
        && p.x_um <= a.x_um.max(b.x_um)
        && p.y_um >= a.y_um.min(b.y_um)
        && p.y_um <= a.y_um.max(b.y_um)
}

fn segments_intersect(a1: Point, a2: Point, b1: Point, b2: Point) -> bool {
    let d1 = orient(b1, b2, a1);
    let d2 = orient(b1, b2, a2);
    let d3 = orient(a1, a2, b1);
    let d4 = orient(a1, a2, b2);
    if ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0)) {
        return true;
    }
    (d1 == 0 && on_segment(b1, b2, a1))
        || (d2 == 0 && on_segment(b1, b2, a2))
        || (d3 == 0 && on_segment(a1, a2, b1))
        || (d4 == 0 && on_segment(a1, a2, b2))
}

/// Point-in-polygon test (ray casting) on a flattened contour.
fn point_in_contour(p: Point, pts: &[Point]) -> bool {
    let n = pts.len();
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let pi = pts[i];
        let pj = pts[j];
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

/// Reverse a contour: preserves the start point, reverses segment order, and
/// swaps each arc's direction.
fn reverse_contour(c: &OutlineContour) -> OutlineContour {
    let n = c.segments.len();
    let mut segments = Vec::with_capacity(n);
    for i in 0..n {
        let k = n - 1 - i;
        let orig = &c.segments[k];
        // The reversed segment's `to` is the original segment's `from`.
        let from = if k == 0 {
            c.start
        } else {
            segment_to(&c.segments[k - 1])
        };
        match orig {
            LineOrArcSegment::Line { .. } => segments.push(LineOrArcSegment::Line { to: from }),
            LineOrArcSegment::Arc {
                center, direction, ..
            } => {
                let reversed = match direction {
                    ArcDirection::Cw => ArcDirection::Ccw,
                    ArcDirection::Ccw => ArcDirection::Cw,
                };
                segments.push(LineOrArcSegment::Arc {
                    to: from,
                    center: *center,
                    direction: reversed,
                });
            }
        }
    }
    OutlineContour {
        id: c.id.clone(),
        kind: c.kind.clone(),
        start: c.start,
        segments,
    }
}

/// Validate and normalize a board outline.
///
/// - Empty outline is allowed (the caller separately enforces that placements
///   and copper are empty).
/// - Non-empty: exactly one outer, unique ids, closed, no self-intersection,
///   cutouts strictly inside the outer and mutually non-overlapping.
/// - Outer is rewound to CCW and cutouts to CW; output order is outer first,
///   then cutouts lexicographically by id.
pub fn normalize_outline(outline: &BoardOutline) -> Result<BoardOutline, OutlineError> {
    if outline.contours.is_empty() {
        return Ok(BoardOutline {
            contours: Vec::new(),
        });
    }

    let mut outers = 0usize;
    let mut ids = BTreeSet::new();
    for (i, c) in outline.contours.iter().enumerate() {
        if !ids.insert(c.id.clone()) {
            return Err(err(
                "OUTLINE_DUPLICATE_ID",
                &format!("/contours/{i}/id"),
                format!("duplicate contour id `{}`", c.id),
            ));
        }
        if c.kind == "outer" {
            outers += 1;
        }
        validate_contour(c, &format!("/contours/{i}"))?;
        let pts = flatten_contour(c);
        if has_self_intersection(&pts) {
            return Err(err(
                "OUTLINE_SELF_INTERSECTION",
                &format!("/contours/{i}"),
                "contour self-intersects or self-touches",
            ));
        }
    }

    if outers != 1 {
        return Err(err(
            "OUTLINE_OUTER_COUNT",
            "/contours",
            "a non-empty outline must have exactly one outer contour",
        ));
    }

    // Normalize winding and order.
    let mut outer: Option<OutlineContour> = None;
    let mut cutouts: Vec<OutlineContour> = Vec::new();
    for c in &outline.contours {
        let pts = flatten_contour(c);
        let want_ccw = c.kind == "outer";
        let ccw = is_ccw(&pts);
        let normalized = if ccw == want_ccw {
            c.clone()
        } else {
            reverse_contour(c)
        };
        if c.kind == "outer" {
            outer = Some(normalized);
        } else {
            cutouts.push(normalized);
        }
    }
    cutouts.sort_by(|a, b| a.id.cmp(&b.id));

    // Cutout containment: every cutout vertex strictly inside the outer, and no
    // cutout touches/overlaps/nests another.
    let outer_pts = flatten_contour(outer.as_ref().expect("outer present"));
    for cutout in &cutouts {
        let cpts = flatten_contour(cutout);
        for p in &cpts {
            if !point_in_contour(*p, &outer_pts) {
                return Err(err(
                    "OUTLINE_CUTOUT_OUTSIDE",
                    "/contours",
                    "cutout is not strictly inside the outer contour",
                ));
            }
        }
        // Cutout must not intersect the outer boundary.
        if contour_intersects(&cpts, &outer_pts) {
            return Err(err(
                "OUTLINE_CUTOUT_TOUCHES_OUTER",
                "/contours",
                "cutout touches the outer contour",
            ));
        }
    }
    for i in 0..cutouts.len() {
        for j in (i + 1)..cutouts.len() {
            let a = flatten_contour(&cutouts[i]);
            let b = flatten_contour(&cutouts[j]);
            if contour_intersects(&a, &b) {
                return Err(err(
                    "OUTLINE_CUTOUT_OVERLAP",
                    "/contours",
                    "cutouts overlap or touch",
                ));
            }
            // Nesting check: a cutout fully inside another is an error.
            if point_in_contour(a[0], &b) || point_in_contour(b[0], &a) {
                return Err(err(
                    "OUTLINE_CUTOUT_NESTED",
                    "/contours",
                    "cutouts must not nest",
                ));
            }
        }
    }

    let mut contours = Vec::with_capacity(1 + cutouts.len());
    contours.push(outer.expect("outer present"));
    contours.extend(cutouts);
    Ok(BoardOutline { contours })
}

/// Whether two closed polygons share any edge intersection (excluding the
/// shared endpoint of adjacent edges within each polygon).
fn contour_intersects(a: &[Point], b: &[Point]) -> bool {
    let na = a.len();
    let nb = b.len();
    for i in 0..na {
        let a1 = a[i];
        let a2 = a[(i + 1) % na];
        for j in 0..nb {
            let b1 = b[j];
            let b2 = b[(j + 1) % nb];
            if segments_intersect(a1, a2, b1, b2) {
                return true;
            }
        }
    }
    false
}

/// The integer bounds of an outline (all contours).
pub fn outline_bounds(outline: &BoardOutline) -> Bounds {
    let mut b = Bounds::empty();
    for c in &outline.contours {
        for p in flatten_contour(c) {
            b = b.union(&Bounds::from_point(p));
        }
    }
    b
}

/// The signed (doubled) area of a contour's flattened polygon.
pub fn contour_signed_area_doubled(c: &OutlineContour) -> i128 {
    signed_area_doubled(&flatten_contour(c))
}

/// The board material area (outer area minus cutout areas) in `um2`, rounded
/// half-away-from-zero.
pub fn outline_area_um2(outline: &BoardOutline) -> i128 {
    let mut total = 0i128;
    for c in &outline.contours {
        let doubled = contour_signed_area_doubled(c);
        total += doubled / 2;
    }
    total
}
