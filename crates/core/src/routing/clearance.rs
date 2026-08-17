//! Clearance probes: nearest obstacle and collisions for a point or path.

use okpcb_contracts::wire::{
    ClearanceProbe, ClearanceResponse, Collision, NearestObstacle, PointUm, ProjectSnapshot,
};

use crate::analysis::model::BoardModel;
use crate::geometry::shape2d::{Shape, d2, shapes_distance_um, shapes_touch};
use crate::units::Point;

fn um(p: Point) -> PointUm {
    PointUm {
        x_um: p.x_um / 2,
        y_um: p.y_um / 2,
    }
}

/// Build the probe shapes from a clearance probe.
fn probe_shapes(probe: &ClearanceProbe) -> Vec<Shape> {
    match probe {
        ClearanceProbe::Point { at } => vec![Shape {
            body: crate::geometry::shape2d::Body::Point(d2(at.x_um, at.y_um)),
            radius: 0,
        }],
        ClearanceProbe::Path { points, width_um } => {
            let mut out = Vec::new();
            for w in points.windows(2) {
                out.push(Shape::capsule(
                    d2(w[0].x_um, w[0].y_um),
                    d2(w[1].x_um, w[1].y_um),
                    *width_um,
                ));
            }
            out
        }
    }
}

/// A representative point for a probe (for witness output).
fn probe_ref_point(probe: &ClearanceProbe) -> Point {
    match probe {
        ClearanceProbe::Point { at } => d2(at.x_um, at.y_um),
        ClearanceProbe::Path { points, .. } => d2(points[0].x_um, points[0].y_um),
    }
}

/// A representative point for a shape (for witness output).
fn shape_ref_point(shape: &Shape) -> Point {
    match &shape.body {
        crate::geometry::shape2d::Body::Point(c) => *c,
        crate::geometry::shape2d::Body::Segment(s) => {
            Point::new((s.a.x_um + s.b.x_um) / 2, (s.a.y_um + s.b.y_um) / 2)
        }
        crate::geometry::shape2d::Body::Polygon(rings) => rings
            .first()
            .and_then(|r| r.first())
            .copied()
            .unwrap_or(Point::new(0, 0)),
    }
}

/// An obstacle for clearance: `(object_ref, layer, shape)`.
struct Obstacle {
    object_ref: String,
    layer: String,
    shape: Shape,
}

/// Gather clearance obstacles: copper (non-same-net, non-ignored), drills, and
/// board edges.
fn gather_obstacles(
    model: &BoardModel,
    layers: &[String],
    net_id: Option<&str>,
    ignore_objects: &[String],
) -> Vec<Obstacle> {
    let mut obstacles = Vec::new();
    for obj in &model.copper {
        if ignore_objects.iter().any(|i| i == &obj.object_ref) {
            continue;
        }
        if let Some(n) = net_id
            && obj.net_id.as_deref() == Some(n)
        {
            continue;
        }
        for l in &obj.layers {
            if !layers.iter().any(|q| q == &l.layer) {
                continue;
            }
            for shape in &l.shapes {
                obstacles.push(Obstacle {
                    object_ref: obj.object_ref.clone(),
                    layer: l.layer.clone(),
                    shape: shape.clone(),
                });
            }
        }
    }

    // Drills (holes are always obstacles, regardless of net).
    for drill in &model.drills {
        let shape = match (drill.diameter_um, drill.slot) {
            (Some(d), None) => Shape::disk(drill.center, d),
            (None, Some((len, wid, rot))) => {
                let a = crate::transform::rotate(rot, -(len - wid), 0);
                let b = crate::transform::rotate(rot, len - wid, 0);
                Shape::capsule(
                    Point::new(drill.center.x_um + a.x_um, drill.center.y_um + a.y_um),
                    Point::new(drill.center.x_um + b.x_um, drill.center.y_um + b.y_um),
                    wid,
                )
            }
            _ => continue,
        };
        obstacles.push(Obstacle {
            object_ref: drill.object_ref.clone(),
            layer: String::new(),
            shape,
        });
    }

    // Board edges (outer + cutout ring edges).
    for ring in model.outline_rings.iter().chain(model.cutout_rings.iter()) {
        let n = ring.len();
        for i in 0..n {
            let a = ring[i];
            let b = ring[(i + 1) % n];
            obstacles.push(Obstacle {
                object_ref: "board:edge".to_string(),
                layer: "Edge.Cuts".to_string(),
                shape: Shape {
                    body: crate::geometry::shape2d::Body::Segment(
                        crate::geometry::engine::Segment::new(a, b),
                    ),
                    radius: 0,
                },
            });
        }
    }

    obstacles
}

/// Compute the clearance response for a probe.
pub fn clearance(
    snapshot: &ProjectSnapshot,
    model: &BoardModel,
    probe: &ClearanceProbe,
    layers: &[String],
    required_clearance_um: i64,
    net_id: Option<&str>,
    ignore_objects: &[String],
) -> ClearanceResponse {
    let probe_shapes = probe_shapes(probe);
    let obstacles = gather_obstacles(model, layers, net_id, ignore_objects);

    let mut collisions: Vec<Collision> = Vec::new();
    let mut nearest: Option<(i64, Obstacle)> = None;

    for obs in obstacles {
        // Min distance and overlap across probe shapes.
        let mut min_dist = i64::MAX;
        let mut overlaps = false;
        for ps in &probe_shapes {
            let d = shapes_distance_um(ps, &obs.shape);
            min_dist = min_dist.min(d);
            if shapes_touch(ps, &obs.shape) {
                overlaps = true;
            }
        }
        if overlaps {
            min_dist = 0;
        }
        let legal = min_dist >= required_clearance_um;
        if !legal {
            collisions.push(Collision {
                object_ref: obs.object_ref.clone(),
                layer: obs.layer.clone(),
                point: um(shape_ref_point(&obs.shape)),
            });
        }
        let take = match &nearest {
            None => true,
            Some((bd, bo)) => {
                min_dist < *bd
                    || (min_dist == *bd && obs.object_ref < bo.object_ref)
                    || (min_dist == *bd && obs.object_ref == bo.object_ref && obs.layer < bo.layer)
            }
        };
        if take {
            nearest = Some((min_dist, obs));
        }
    }

    collisions.sort_by(|a, b| {
        a.object_ref
            .cmp(&b.object_ref)
            .then_with(|| a.layer.cmp(&b.layer))
            .then_with(|| a.point.x_um.cmp(&b.point.x_um))
            .then_with(|| a.point.y_um.cmp(&b.point.y_um))
    });

    let nearest = nearest.map(|(dist, obs)| {
        let probe_shape = &probe_shapes[0];
        NearestObstacle {
            object_ref: obs.object_ref.clone(),
            layer: obs.layer.clone(),
            probe_point: um(probe_ref_point(probe)),
            obstacle_point: um(shape_ref_point(&obs.shape)),
            actual_clearance_um: dist,
            overlap: shapes_touch(probe_shape, &obs.shape),
        }
    });

    let actual_clearance_um = nearest.as_ref().map(|n| n.actual_clearance_um);

    ClearanceResponse {
        project_id: snapshot.id.clone(),
        revision: snapshot.revision,
        legal: collisions.is_empty(),
        required_clearance_um,
        actual_clearance_um,
        nearest,
        collisions,
    }
}
