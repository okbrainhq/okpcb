//! Resolved (derived, never persisted) copper geometry: traces, vias, zone
//! intents, and conductive regions converted into exact 2-D shapes and bounds.

use okpcb_contracts::wire::{ConductiveRegion, LineOrArcSegment, Trace, Via, ZoneIntent};

use crate::geometry::engine::Rings;
use crate::geometry::shape2d::{ArcGeom, Shape, d2, flatten_arc_points};
use crate::layer::expand_pth_span;
use crate::transform::ArcDirection;
use crate::units::{Bounds, Point};

/// A resolved trace: a set of stroke primitives on one layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTrace {
    pub id: String,
    pub net_id: String,
    pub layer: String,
    pub width_um: i64,
    pub primitives: Vec<Shape>,
    pub bounds: Bounds,
    /// The exact centerline length in micrometres (rounded half-away after
    /// fixed-point accumulation).
    pub length_um: i64,
}

/// A resolved via.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedVia {
    pub id: String,
    pub net_id: String,
    pub position: Point,
    pub diameter_um: i64,
    pub drill_um: i64,
    pub span: Vec<String>,
    pub bounds: Bounds,
}

/// A resolved conductive region.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedRegion {
    pub id: String,
    pub net_id: String,
    pub layer: String,
    pub rings: Rings,
    pub bounds: Bounds,
}

/// A resolved zone intent (non-conductive metadata).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedZoneIntent {
    pub id: String,
    pub net_id: String,
    pub layer: String,
    pub rings: Rings,
    pub clearance_um: i64,
    pub priority: i64,
    pub bounds: Bounds,
}

fn floor_div2(v: i64) -> i64 {
    v.div_euclid(2)
}

fn ceil_div2(v: i64) -> i64 {
    (v + 1).div_euclid(2)
}

fn bounds_from_doubled(min_x: i64, min_y: i64, max_x: i64, max_y: i64) -> Bounds {
    Bounds::new(
        floor_div2(min_x),
        floor_div2(min_y),
        ceil_div2(max_x),
        ceil_div2(max_y),
    )
}

/// Convert a wire point into a doubled point.
pub fn wire_point(x_um: i64, y_um: i64) -> Point {
    d2(x_um, y_um)
}

fn arc_direction(d: okpcb_contracts::wire::ArcDirection) -> ArcDirection {
    match d {
        okpcb_contracts::wire::ArcDirection::Cw => ArcDirection::Clockwise,
        okpcb_contracts::wire::ArcDirection::Ccw => ArcDirection::CounterClockwise,
    }
}

/// Resolve a trace into stroke primitives and bounds.
pub fn resolve_trace(trace: &Trace) -> ResolvedTrace {
    let mut primitives: Vec<Shape> = Vec::new();
    let mut current = d2(trace.start.x_um, trace.start.y_um);
    let mut min_x = current.x_um;
    let mut min_y = current.y_um;
    let mut max_x = current.x_um;
    let mut max_y = current.y_um;

    // Fixed-point (doubled) length accumulation.
    let mut length_x2: i128 = 0;

    for seg in &trace.path {
        match seg {
            LineOrArcSegment::Line { to } => {
                let to = d2(to.x_um, to.y_um);
                let dx = (to.x_um - current.x_um) as i128;
                let dy = (to.y_um - current.y_um) as i128;
                length_x2 += crate::geometry::engine::isqrt_i128(dx * dx + dy * dy);
                primitives.push(Shape::capsule(current, to, trace.width_um));
                current = to;
            }
            LineOrArcSegment::Arc {
                to,
                center,
                direction,
            } => {
                let to = d2(to.x_um, to.y_um);
                let center = d2(center.x_um, center.y_um);
                let arc = ArcGeom::new(center, current, to, arc_direction(*direction));
                let pts = flatten_arc_points(&arc);
                for p in pts {
                    let dx = (p.x_um - current.x_um) as i128;
                    let dy = (p.y_um - current.y_um) as i128;
                    length_x2 += crate::geometry::engine::isqrt_i128(dx * dx + dy * dy);
                    primitives.push(Shape::capsule(current, p, trace.width_um));
                    current = p;
                }
            }
        }
        min_x = min_x.min(current.x_um);
        min_y = min_y.min(current.y_um);
        max_x = max_x.max(current.x_um);
        max_y = max_y.max(current.y_um);
    }

    let half = trace.width_um;
    let bounds = bounds_from_doubled(min_x - half, min_y - half, max_x + half, max_y + half);
    // Length: doubled -> um via round-half-away on the doubled value.
    let length_um = ((length_x2 + 1) / 2) as i64;

    ResolvedTrace {
        id: trace.id.clone(),
        net_id: trace.net_id.clone(),
        layer: trace.layer.clone(),
        width_um: trace.width_um,
        primitives,
        bounds,
        length_um,
    }
}

/// Resolve a via.
///
/// The wire span is the physical through endpoints (contract-frozen to
/// `["F.Cu", "B.Cu"]`); the *resolved* span expands it to every physical
/// copper layer between those endpoints on `stackup`, so the via's copper is
/// placed on the inner planes too (antipads/plane-connect depend on it).
pub fn resolve_via(via: &Via, stackup: &[String]) -> ResolvedVia {
    let r = (via.diameter_um + 1) / 2;
    let position = d2(via.position.x_um, via.position.y_um);
    let bounds = Bounds::new(
        via.position.x_um - r,
        via.position.y_um - r,
        via.position.x_um + r,
        via.position.y_um + r,
    );
    let span = match (via.span.first(), via.span.last()) {
        (Some(from), Some(to)) if from != to => expand_pth_span(from, to, stackup),
        (Some(layer), _) => vec![layer.clone()],
        _ => via.span.clone(),
    };
    ResolvedVia {
        id: via.id.clone(),
        net_id: via.net_id.clone(),
        position,
        diameter_um: via.diameter_um,
        drill_um: via.drill_um,
        span,
        bounds,
    }
}

/// Resolve a conductive region.
pub fn resolve_region(region: &ConductiveRegion) -> ResolvedRegion {
    let rings: Rings = region
        .rings
        .iter()
        .map(|r| r.iter().map(|p| d2(p.x_um, p.y_um)).collect())
        .collect();
    let bounds = rings_bounds(&rings);
    ResolvedRegion {
        id: region.id.clone(),
        net_id: region.net_id.clone(),
        layer: region.layer.clone(),
        rings,
        bounds,
    }
}

/// Resolve a zone intent (non-conductive).
pub fn resolve_zone_intent(zone: &ZoneIntent) -> ResolvedZoneIntent {
    let rings: Rings = zone
        .boundary
        .rings
        .iter()
        .map(|r| r.iter().map(|p| d2(p.x_um, p.y_um)).collect())
        .collect();
    let bounds = rings_bounds(&rings);
    ResolvedZoneIntent {
        id: zone.id.clone(),
        net_id: zone.net_id.clone(),
        layer: zone.layer.clone(),
        rings,
        clearance_um: zone.clearance_um,
        priority: zone.priority,
        bounds,
    }
}

fn rings_bounds(rings: &Rings) -> Bounds {
    let mut min_x = i64::MAX;
    let mut min_y = i64::MAX;
    let mut max_x = i64::MIN;
    let mut max_y = i64::MIN;
    for ring in rings {
        for p in ring {
            min_x = min_x.min(p.x_um);
            min_y = min_y.min(p.y_um);
            max_x = max_x.max(p.x_um);
            max_y = max_y.max(p.y_um);
        }
    }
    if min_x == i64::MAX {
        return Bounds::empty();
    }
    bounds_from_doubled(min_x, min_y, max_x, max_y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use okpcb_contracts::wire::PointUm;

    #[test]
    fn via_span_expands_through_four_layer_stackup() {
        let stackup: Vec<String> = ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let via = Via {
            id: "v1".into(),
            net_id: "n1".into(),
            position: PointUm { x_um: 1000, y_um: 2000 },
            diameter_um: 600,
            drill_um: 300,
            span: vec!["F.Cu".into(), "B.Cu".into()],
        };
        let resolved = resolve_via(&via, &stackup);
        assert_eq!(resolved.span, stackup, "through via must span all four copper layers");
    }
}
