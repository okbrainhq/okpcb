//! Exact overlap predicate tests.

use okpcb_core::geometry::shape2d::{Shape, d2, shapes_distance_um, shapes_touch};

fn disk(x: i64, y: i64, d: i64) -> Shape {
    Shape::disk(d2(x, y), d)
}

fn cap(a: (i64, i64), b: (i64, i64), w: i64) -> Shape {
    Shape::capsule(d2(a.0, a.1), d2(b.0, b.1), w)
}

#[test]
fn disk_disk_touch_and_gap() {
    assert!(shapes_touch(&disk(0, 0, 600), &disk(600, 0, 600)));
    assert!(!shapes_touch(&disk(0, 0, 600), &disk(601, 0, 600)));
    assert_eq!(shapes_distance_um(&disk(0, 0, 600), &disk(601, 0, 600)), 1);
}

#[test]
fn capsule_capsule_round_caps() {
    // Round caps touch exactly.
    assert!(shapes_touch(
        &cap((0, 0), (10000, 0), 200),
        &cap((10200, 0), (20000, 0), 200)
    ));
    // 1 um gap.
    assert!(!shapes_touch(
        &cap((0, 0), (10000, 0), 200),
        &cap((10201, 0), (20000, 0), 200)
    ));
    assert_eq!(
        shapes_distance_um(
            &cap((0, 0), (10000, 0), 200),
            &cap((10201, 0), (20000, 0), 200)
        ),
        1
    );
}

#[test]
fn disk_rect_overlap() {
    let rect = Shape::rect(okpcb_core::geometry::shape2d::rect_corners(
        d2(0, 0),
        1000,
        1000,
        0,
    ));
    assert!(shapes_touch(&disk(0, 0, 200), &rect));
    assert!(!shapes_touch(&disk(2000, 2000, 200), &rect));
}
