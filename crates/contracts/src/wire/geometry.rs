//! Geometry wire types (mirrors `geometry.schema.json`).
//!
//! These DTOs are exact Serde mirrors of the frozen v1 geometry primitives:
//! line/arc segments, polygon rings, the five pad shapes, the six graphic
//! kinds, and the board outline. JSON Schema validation remains authoritative
//! before deserialization.

use serde::{Deserialize, Serialize};

use crate::wire::common::{PointUm, SizeUm};

/// An arc sweep direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArcDirection {
    Cw,
    Ccw,
}

impl ArcDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            ArcDirection::Cw => "cw",
            ArcDirection::Ccw => "ccw",
        }
    }

    pub fn reversed(self) -> Self {
        match self {
            ArcDirection::Cw => ArcDirection::Ccw,
            ArcDirection::Ccw => ArcDirection::Cw,
        }
    }
}

/// A straight line segment to an absolute `to` point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum LineOrArcSegment {
    Line {
        to: PointUm,
    },
    Arc {
        to: PointUm,
        center: PointUm,
        direction: ArcDirection,
    },
}

/// A polygon ring: an ordered list of points (never repeated closing point).
pub type RingUm = Vec<PointUm>;

/// A polygon: an outer ring plus zero or more hole rings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolygonUm {
    pub rings: Vec<RingUm>,
}

/// A pad shape (one of the five frozen kinds).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PadShape {
    Circle {
        diameter_um: i64,
    },
    Rect {
        size: SizeUm,
    },
    #[serde(rename = "roundrect")]
    RoundRect {
        size: SizeUm,
        radius_um: i64,
    },
    Oval {
        size: SizeUm,
    },
    Polygon {
        rings: Vec<RingUm>,
    },
}

/// Horizontal text justification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HorizontalJustify {
    Left,
    Center,
    Right,
}

/// Vertical text justification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VerticalJustify {
    Bottom,
    Middle,
    Top,
}

/// A footprint graphic (one of the six frozen kinds). The `layer` is an
/// absolute physical layer (the frozen schema does not admit side-relative
/// graphic selectors).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Graphic {
    Line {
        id: String,
        layer: String,
        from: PointUm,
        to: PointUm,
        width_um: i64,
    },
    Arc {
        id: String,
        layer: String,
        from: PointUm,
        to: PointUm,
        center: PointUm,
        direction: ArcDirection,
        width_um: i64,
    },
    Polygon {
        id: String,
        layer: String,
        rings: Vec<RingUm>,
        filled: bool,
        width_um: Option<i64>,
    },
    Rect {
        id: String,
        layer: String,
        center: PointUm,
        size: SizeUm,
        rotation_mdeg: i64,
        filled: bool,
        width_um: Option<i64>,
    },
    Circle {
        id: String,
        layer: String,
        center: PointUm,
        radius_um: i64,
        filled: bool,
        width_um: Option<i64>,
    },
    Text {
        id: String,
        layer: String,
        at: PointUm,
        text: String,
        font_size: SizeUm,
        stroke_width_um: i64,
        rotation_mdeg: i64,
        mirrored: bool,
        horizontal_justify: HorizontalJustify,
        vertical_justify: VerticalJustify,
    },
}

impl Graphic {
    /// The stable graphic id.
    pub fn id(&self) -> &str {
        match self {
            Graphic::Line { id, .. }
            | Graphic::Arc { id, .. }
            | Graphic::Polygon { id, .. }
            | Graphic::Rect { id, .. }
            | Graphic::Circle { id, .. }
            | Graphic::Text { id, .. } => id,
        }
    }

    /// The absolute layer this graphic lives on.
    pub fn layer(&self) -> &str {
        match self {
            Graphic::Line { layer, .. }
            | Graphic::Arc { layer, .. }
            | Graphic::Polygon { layer, .. }
            | Graphic::Rect { layer, .. }
            | Graphic::Circle { layer, .. }
            | Graphic::Text { layer, .. } => layer,
        }
    }
}

/// A board outline contour: a closed line/arc path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutlineContour {
    pub id: String,
    pub kind: String,
    pub start: PointUm,
    pub segments: Vec<LineOrArcSegment>,
}

/// A board outline: one outer contour plus zero or more cutouts.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoardOutline {
    pub contours: Vec<OutlineContour>,
}
