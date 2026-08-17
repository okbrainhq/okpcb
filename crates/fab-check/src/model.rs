//! Normalized manufacturing model produced by the independent parsers.
//!
//! Geometry is materialized into analytic `Disk`/`Polygon`/`Capsule` pieces so
//! the connectivity and rule engines never re-apply transform state.

use crate::transform::Pt;

/// Materialized plotted geometry (micrometres).
#[derive(Debug, Clone)]
pub enum CamGeometry {
    /// A filled disk (circle flash, via annulus, round drill barrel).
    Disk { center: Pt, radius: i64 },
    /// A filled polygon (rect/oval/roundrect/polygon flash, region material).
    Polygon { rings: Vec<Vec<Pt>> },
    /// A thickened segment (trace/graphic stroke).
    Capsule { a: Pt, b: Pt, width: i64 },
    /// A G36 region contour stream (outer dark + hole clear).
    Region { contours: Vec<(bool, Vec<Pt>)> },
}

/// One plotted object on a manufacturing layer.
#[derive(Debug, Clone)]
pub struct CamObject {
    /// Dark (material) or clear (void).
    pub dark: bool,
    /// The aperture function string (e.g. `SMDPad,CuDef`), empty if none.
    pub function: String,
    pub net: Option<String>,
    pub pin: Option<(String, String)>,
    pub geometry: CamGeometry,
}

/// One parsed manufacturing layer.
#[derive(Debug, Clone)]
pub struct CamLayer {
    pub name: String,
    pub function: String,
    pub polarity_positive: bool,
    pub objects: Vec<CamObject>,
}

/// A normalized profile (outer + cutouts).
#[derive(Debug, Clone, Default)]
pub struct NormalizedProfile {
    pub outer: Vec<Pt>,
    pub cutouts: Vec<Vec<Pt>>,
    pub origin: Pt,
}

/// A parsed drill (round or slot, plated or non-plated).
#[derive(Debug, Clone)]
pub struct ParsedDrill {
    pub plated: bool,
    pub round: Option<(Pt, i64)>,
    pub slot: Option<SlotGeom>,
}

#[derive(Debug, Clone)]
pub struct SlotGeom {
    pub from: Pt,
    pub to: Pt,
    pub width: i64,
}

/// A parsed BOM group.
#[derive(Debug, Clone)]
pub struct ParsedBomGroup {
    pub designators: Vec<String>,
    pub footprint: String,
    pub quantity: i64,
    pub value: String,
    pub lcsc: String,
}

/// A parsed CPL placement.
#[derive(Debug, Clone)]
pub struct ParsedCplPlacement {
    pub designator: String,
    pub mid_x_um: i64,
    pub mid_y_um: i64,
    pub rotation_mdeg: i64,
    pub layer: String,
    pub value: String,
    pub package: String,
}

/// The complete parsed manufacturing set.
#[derive(Debug, Clone, Default)]
pub struct ParsedFabSet {
    pub layers: Vec<CamLayer>,
    pub profile: NormalizedProfile,
    pub drills: Vec<ParsedDrill>,
    pub bom: Vec<ParsedBomGroup>,
    pub cpl: Vec<ParsedCplPlacement>,
    pub member_names: Vec<String>,
}
