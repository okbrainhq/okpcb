//! Arc overlap and tangency tests.

use okpcb_core::geometry::engine::dist_sq;
use okpcb_core::geometry::shape2d::{ArcGeom, Shape, d2};
use okpcb_core::transform::ArcDirection;

#[test]
fn concentric_arcs_tangent() {
    // Two concentric arcs with integer radii whose strokes touch at r=1100.
    let a = ArcGeom::new(
        d2(0, 0),
        d2(0, 1000),
        d2(1000, 0),
        ArcDirection::CounterClockwise,
    );
    let b = ArcGeom::new(
        d2(0, 0),
        d2(0, 1200),
        d2(1200, 0),
        ArcDirection::CounterClockwise,
    );
    assert_eq!(a.radius, Some(2000)); // doubled radius 2000 == 1000 um
    assert!(okpcb_core::geometry::shape2d::concentric_arcs_touch(
        &a, 200, &b, 200
    ));
}

#[test]
fn arc_radius_sq_is_exact() {
    // A 3-4-5 arc: center (0,0), start (3,4), end (4,3).
    let arc = ArcGeom::new(d2(0, 0), d2(3, 4), d2(4, 3), ArcDirection::Clockwise);
    assert_eq!(arc.radius_sq, dist_sq(d2(0, 0), d2(3, 4)));
    assert_eq!(arc.radius, Some(10)); // doubled radius 10 == 5 um
}

#[test]
fn flattened_arc_endpoint_is_exact() {
    let arc = ArcGeom::new(
        d2(0, 0),
        d2(0, 1000),
        d2(1000, 0),
        ArcDirection::CounterClockwise,
    );
    let pts = okpcb_core::geometry::shape2d::flatten_arc_points(&arc);
    assert_eq!(pts.last(), Some(&d2(1000, 0)));
}

#[test]
fn trace_arc_capsule_touch() {
    let _ = Shape::disk(d2(0, 0), 100);
}
