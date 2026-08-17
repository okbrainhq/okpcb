//! Region hole connectivity semantics.

use okpcb_core::geometry::engine::point_in_polygon;
use okpcb_core::geometry::shape2d::{Shape, d2, shapes_touch};

#[test]
fn disk_strictly_inside_hole_does_not_touch() {
    let rings = vec![
        vec![d2(0, 0), d2(10000, 0), d2(10000, 10000), d2(0, 10000)],
        vec![
            d2(4000, 4000),
            d2(6000, 4000),
            d2(6000, 6000),
            d2(4000, 6000),
        ],
    ];
    let region = Shape::polygon(rings.clone());
    let disk = Shape::disk(d2(5000, 5000), 1000);
    assert!(!shapes_touch(&region, &disk));
}

#[test]
fn disk_on_hole_boundary_is_material() {
    // A point exactly on the hole boundary is material (closed set).
    let rings = vec![
        vec![d2(0, 0), d2(10000, 0), d2(10000, 10000), d2(0, 10000)],
        vec![
            d2(4000, 4000),
            d2(6000, 4000),
            d2(6000, 6000),
            d2(4000, 6000),
        ],
    ];
    assert!(point_in_polygon(d2(4000, 4000), &rings));
}

#[test]
fn disk_outside_region_touches_at_outer_boundary() {
    let rings = vec![vec![d2(0, 0), d2(10000, 0), d2(10000, 10000), d2(0, 10000)]];
    let region = Shape::polygon(rings);
    // Disk centered on the boundary (0, 5000) touches.
    let disk = Shape::disk(d2(0, 5000), 200);
    assert!(shapes_touch(&region, &disk));
}
