//! Resolved (derived, never persisted) footprint model.

use okpcb_contracts::wire::ThermalOverride;

use crate::geometry::ResolvedShape;
use crate::units::{Bounds, Point, Size};

/// One resolved aperture (copper/mask/paste) on a single physical layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedAperture {
    pub layer: String,
    pub shape: ResolvedShape,
    pub bounds: Bounds,
}

/// A resolved drill (round or slot).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedDrillKind {
    Round {
        center: Point,
        diameter_um: i64,
    },
    Slot {
        center: Point,
        length_um: i64,
        width_um: i64,
        rotation_mdeg: i64,
        centerline_from: Point,
        centerline_to: Point,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedDrill {
    pub plated: bool,
    pub kind: ResolvedDrillKind,
    pub bounds: Bounds,
}

/// A fully resolved pad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPad {
    pub number: String,
    pub kind: String,
    pub center: Point,
    pub orientation_mdeg: i64,
    pub copper: Vec<ResolvedAperture>,
    pub mask: Vec<ResolvedAperture>,
    pub paste: Vec<ResolvedAperture>,
    pub drill: Option<ResolvedDrill>,
    pub zone_connect: String,
    pub thermal: Option<ThermalOverride>,
    pub copper_bounds: Option<Bounds>,
    pub overall_bounds: Bounds,
}

/// A resolved footprint graphic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedGraphic {
    Line {
        id: String,
        layer: String,
        from: Point,
        to: Point,
        width_um: i64,
    },
    Arc {
        id: String,
        layer: String,
        from: Point,
        to: Point,
        center: Point,
        direction: crate::transform::ArcDirection,
        width_um: i64,
    },
    Polygon {
        id: String,
        layer: String,
        rings: Vec<Vec<Point>>,
        filled: bool,
        width_um: Option<i64>,
    },
    Rect {
        id: String,
        layer: String,
        center: Point,
        size: Size,
        rotation_mdeg: i64,
        filled: bool,
        width_um: Option<i64>,
    },
    Circle {
        id: String,
        layer: String,
        center: Point,
        radius_um: i64,
        filled: bool,
        width_um: Option<i64>,
    },
    Text {
        id: String,
        layer: String,
        at: Point,
        text: String,
        font_size: Size,
        stroke_width_um: i64,
        rotation_mdeg: i64,
        mirrored: bool,
        horizontal_justify: String,
        vertical_justify: String,
    },
}

impl ResolvedGraphic {
    pub fn id(&self) -> &str {
        match self {
            ResolvedGraphic::Line { id, .. }
            | ResolvedGraphic::Arc { id, .. }
            | ResolvedGraphic::Polygon { id, .. }
            | ResolvedGraphic::Rect { id, .. }
            | ResolvedGraphic::Circle { id, .. }
            | ResolvedGraphic::Text { id, .. } => id,
        }
    }

    pub fn layer(&self) -> &str {
        match self {
            ResolvedGraphic::Line { layer, .. }
            | ResolvedGraphic::Arc { layer, .. }
            | ResolvedGraphic::Polygon { layer, .. }
            | ResolvedGraphic::Rect { layer, .. }
            | ResolvedGraphic::Circle { layer, .. }
            | ResolvedGraphic::Text { layer, .. } => layer,
        }
    }

    /// The integer bounds of the graphic.
    pub fn bounds(&self) -> Bounds {
        match self {
            ResolvedGraphic::Line { from, to, .. } => {
                Bounds::from_point(*from).union(&Bounds::from_point(*to))
            }
            ResolvedGraphic::Arc {
                from, to, center, ..
            } => {
                let mut b = Bounds::from_point(*from).union(&Bounds::from_point(*to));
                // Conservative: include the arc's radial extents via the center.
                b = b.union(&Bounds::from_point(*center));
                b
            }
            ResolvedGraphic::Polygon { rings, .. } => crate::geometry::polygon_bounds(rings),
            ResolvedGraphic::Rect {
                center,
                size,
                rotation_mdeg,
                ..
            } => {
                let shape = ResolvedShape::Rect {
                    center: *center,
                    size: *size,
                    rotation_mdeg: *rotation_mdeg,
                };
                shape.bounds()
            }
            ResolvedGraphic::Circle {
                center, radius_um, ..
            } => Bounds::centered(*center, *radius_um, *radius_um),
            ResolvedGraphic::Text { at, .. } => Bounds::from_point(*at),
        }
    }
}

/// A resolved courtyard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedCourtyard {
    pub layer: String,
    pub rings: Vec<Vec<Point>>,
    pub bounds: Bounds,
}

/// The complete resolved footprint for one placement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedFootprint {
    pub part_id: String,
    pub footprint_id: String,
    pub pads: Vec<ResolvedPad>,
    pub graphics: Vec<ResolvedGraphic>,
    pub courtyard: Option<ResolvedCourtyard>,
    pub body_bounds: Bounds,
    pub render_bounds: Bounds,
}
