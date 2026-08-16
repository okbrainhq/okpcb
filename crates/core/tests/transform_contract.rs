//! Transform contract vectors (plan §3.2, §3.3, §3.4).

use okpcb_core::layer::Side;
use okpcb_core::transform::{
    ArcDirection, Q, cos_coef, resolve_arc_direction, resolve_orientation, rewind_outer_ccw,
    rotate, sin_coef, transform_point,
};
use okpcb_core::units::Point;

fn p(x: i64, y: i64) -> Point {
    Point::new(x, y)
}

#[test]
fn verified_q32_coefficients() {
    let q = Q as i64;
    let cases: &[(i64, i64, i64)] = &[
        (0, q, 0),
        (22_500, 3_968_032_378, 1_643_612_827),
        (45_000, 3_037_000_500, 3_037_000_500),
        (60_000, 2_147_483_648, 3_719_550_787),
        (90_000, 0, q),
        (180_000, -q, 0),
        (270_000, 0, -q),
    ];
    for (angle, c, s) in cases {
        assert_eq!(cos_coef(*angle), *c, "cos({angle})");
        assert_eq!(sin_coef(*angle), *s, "sin({angle})");
    }
}

#[test]
fn verified_rotation_results() {
    // (angle, (1000,0) result, (1000,2000) result)
    let cases: &[(i64, Point, Point)] = &[
        (0, p(1000, 0), p(1000, 2000)),
        (22_500, p(924, 383), p(159, 2230)),
        (45_000, p(707, 707), p(-707, 2121)),
        (60_000, p(500, 866), p(-1232, 1866)),
        (90_000, p(0, 1000), p(-2000, 1000)),
        (180_000, p(-1000, 0), p(-1000, -2000)),
        (270_000, p(0, -1000), p(2000, -1000)),
    ];
    for (angle, r1, r2) in cases {
        assert_eq!(rotate(*angle, 1000, 0), *r1, "rotate({angle},1000,0)");
        assert_eq!(rotate(*angle, 1000, 2000), *r2, "rotate({angle},1000,2000)");
    }
}

#[test]
fn front_cardinals() {
    let pos = p(10_000, 20_000);
    let origin = p(0, 0);
    let local = p(1000, 2000);
    let cases = [
        (0, p(11_000, 22_000)),
        (90_000, p(8_000, 21_000)),
        (180_000, p(9_000, 18_000)),
        (270_000, p(12_000, 19_000)),
    ];
    for (rot, expected) in cases {
        assert_eq!(
            transform_point(pos, rot, Side::Front, origin, local),
            expected
        );
    }
}

#[test]
fn back_cardinals() {
    let pos = p(10_000, 20_000);
    let origin = p(0, 0);
    let local = p(1000, 2000);
    let cases = [
        (0, p(9_000, 22_000)),
        (90_000, p(8_000, 19_000)),
        (180_000, p(11_000, 18_000)),
        (270_000, p(12_000, 21_000)),
    ];
    for (rot, expected) in cases {
        assert_eq!(
            transform_point(pos, rot, Side::Back, origin, local),
            expected
        );
    }
}

#[test]
fn nonzero_origin_order() {
    // Origin (100,-200), local point (1100,1800) => effective local (1000,2000).
    let origin = p(100, -200);
    let local = p(1100, 1800);
    let world = transform_point(p(10_000, 20_000), 90_000, Side::Back, origin, local);
    assert_eq!(world, p(8_000, 19_000));
}

#[test]
fn round_half_away() {
    // 60 degrees: rotate (1,0) and (-1,0) must round half-away from zero.
    assert_eq!(rotate(60_000, 1, 0), p(1, 1));
    assert_eq!(rotate(60_000, -1, 0), p(-1, -1));
}

#[test]
fn resolved_orientation() {
    // Back placement, rotation 90000, local angle 30000 -> 240000.
    assert_eq!(resolve_orientation(90_000, Side::Back, 30_000), 240_000);
    assert_eq!(resolve_orientation(90_000, Side::Front, 30_000), 120_000);
    assert_eq!(resolve_orientation(0, Side::Front, 359_999), 359_999);
    assert_eq!(resolve_orientation(0, Side::Back, 0), 180_000);
}

#[test]
fn arc_direction_reversal() {
    assert_eq!(
        resolve_arc_direction(Side::Front, ArcDirection::CounterClockwise),
        ArcDirection::CounterClockwise
    );
    assert_eq!(
        resolve_arc_direction(Side::Back, ArcDirection::CounterClockwise),
        ArcDirection::Clockwise
    );
    assert_eq!(
        resolve_arc_direction(Side::Back, ArcDirection::Clockwise),
        ArcDirection::CounterClockwise
    );
}

#[test]
fn ring_winding_rewound() {
    // CCW triangle, back placement + 90deg mirror+rotate => CW, then rewind CCW.
    let ring = [p(0, 0), p(1000, 0), p(0, 1000)];
    let mirrored = ring
        .iter()
        .map(|q| {
            let lx = -q.x_um;
            let ly = q.y_um;
            rotate(90_000, lx, ly)
        })
        .collect::<Vec<_>>();
    assert_eq!(mirrored, vec![p(0, 0), p(0, -1000), p(-1000, 0)]);
    assert!(!okpcb_core::transform::is_ccw(&mirrored));
    let rewound = rewind_outer_ccw(&mirrored);
    assert!(okpcb_core::transform::is_ccw(&rewound));
    assert_eq!(rewound, vec![p(-1000, 0), p(0, -1000), p(0, 0)]);
}
