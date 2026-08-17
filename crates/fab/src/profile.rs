//! The frozen `jlcpcb` export profile (plan §3).
//!
//! This is data, not scattered conditionals: one manufacturing origin, one
//! Y-axis convention (Y-up, no inversion), one side/rotation convention, and one
//! numeric rounding rule feed every exporter.

use okpcb_contracts::wire::BoardOutline;
use okpcb_core::angle::normalize_angle_mdeg;
use okpcb_core::board::outline::{flatten_contour, normalize_outline};
use okpcb_core::units::Point;

/// The single supported export profile. The `V1` is internal; the wire literal
/// remains `"jlcpcb"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JlcpcbV1;

impl JlcpcbV1 {
    pub const NAME: &'static str = "jlcpcb";

    /// Bottom-side reflection conversion (plan §3.3).
    pub const SIDE_ADJUSTMENT_F_MDEG: i64 = 0;
    pub const SIDE_ADJUSTMENT_B_MDEG: i64 = 180_000;

    /// The side adjustment for a canonical side token (`F`/`B`).
    pub fn side_adjustment_mdeg(side: &str) -> i64 {
        match side {
            "F" => Self::SIDE_ADJUSTMENT_F_MDEG,
            "B" => Self::SIDE_ADJUSTMENT_B_MDEG,
            _ => 0,
        }
    }

    /// `assembly_rotation = normalize_0_360(rotation + side_adjustment + offset)`.
    pub fn assembly_rotation_mdeg(
        placement_rotation_mdeg: i64,
        side: &str,
        rotation_offset_mdeg: i64,
    ) -> i64 {
        normalize_angle_mdeg(
            placement_rotation_mdeg + Self::side_adjustment_mdeg(side) + rotation_offset_mdeg,
        )
    }

    /// The manufacturing origin: the lower-left corner of the outer profile's
    /// exact board-space bounding box (including curved extrema). Cutouts do not
    /// affect it. Returns `None` when there is no valid single outer profile.
    pub fn origin_um(outline: &BoardOutline) -> Option<Point> {
        let normalized = normalize_outline(outline).ok()?;
        let mut min_x = i64::MAX;
        let mut min_y = i64::MAX;
        for contour in &normalized.contours {
            if contour.kind != "outer" {
                continue;
            }
            for p in flatten_contour(contour) {
                min_x = min_x.min(p.x_um);
                min_y = min_y.min(p.y_um);
            }
        }
        if min_x == i64::MAX {
            return None;
        }
        Some(Point::new(min_x, min_y))
    }

    /// Translate a board-space point into manufacturing coordinates.
    pub fn board_to_fab(p: Point, origin: Point) -> Point {
        Point::new(p.x_um - origin.x_um, p.y_um - origin.y_um)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use okpcb_contracts::wire::{LineOrArcSegment, OutlineContour, PointUm};

    fn square(min_x: i64, min_y: i64, size: i64) -> BoardOutline {
        BoardOutline {
            contours: vec![OutlineContour {
                id: "o".into(),
                kind: "outer".into(),
                start: PointUm {
                    x_um: min_x,
                    y_um: min_y,
                },
                segments: vec![
                    LineOrArcSegment::Line {
                        to: PointUm {
                            x_um: min_x + size,
                            y_um: min_y,
                        },
                    },
                    LineOrArcSegment::Line {
                        to: PointUm {
                            x_um: min_x + size,
                            y_um: min_y + size,
                        },
                    },
                    LineOrArcSegment::Line {
                        to: PointUm {
                            x_um: min_x,
                            y_um: min_y + size,
                        },
                    },
                    LineOrArcSegment::Line {
                        to: PointUm {
                            x_um: min_x,
                            y_um: min_y,
                        },
                    },
                ],
            }],
        }
    }

    #[test]
    fn origin_is_outer_bbox_min() {
        let outline = square(-5000, 3000, 10000);
        let origin = JlcpcbV1::origin_um(&outline).unwrap();
        assert_eq!(origin, Point::new(-5000, 3000));
    }

    #[test]
    fn rotation_vectors() {
        assert_eq!(JlcpcbV1::assembly_rotation_mdeg(0, "F", 0), 0);
        assert_eq!(JlcpcbV1::assembly_rotation_mdeg(0, "B", 0), 180_000);
        assert_eq!(JlcpcbV1::assembly_rotation_mdeg(90_000, "B", 0), 270_000);
        assert_eq!(JlcpcbV1::assembly_rotation_mdeg(0, "F", -180_000), 180_000);
        assert_eq!(JlcpcbV1::assembly_rotation_mdeg(359_999, "F", 1), 0);
    }

    #[test]
    fn board_to_fab_translates() {
        let p = JlcpcbV1::board_to_fab(Point::new(10000, 20000), Point::new(-5000, 3000));
        assert_eq!(p, Point::new(15000, 17000));
    }
}
