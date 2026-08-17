//! The derived, resolved board model (never persisted) consumed by connectivity,
//! DRC, spatial queries, clearance probes, and the ratsnest.

use okpcb_contracts::wire::NetClass;

use crate::copper::resolved::{ResolvedRegion, ResolvedTrace, ResolvedVia, ResolvedZoneIntent};
use crate::geometry::shape2d::Shape;
use crate::units::{Bounds, Point};

/// A kind of conductive object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CopperKind {
    Pad,
    Trace,
    Via,
    Region,
}

/// A conductive object's copper on one physical layer.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerCopper {
    pub layer: String,
    pub shapes: Vec<Shape>,
    pub bounds: Bounds,
}

/// A single conductive object (pad, trace, via, or region) with its per-layer
/// copper.
#[derive(Debug, Clone, PartialEq)]
pub struct ConductiveObject {
    pub object_ref: String,
    pub kind: CopperKind,
    pub net_id: Option<String>,
    /// Whether this is a conductive pad (SMD/PTH), not NPTH.
    pub conductive: bool,
    pub layers: Vec<LayerCopper>,
    pub bounds: Bounds,
}

/// A resolved drill (owned by a pad or via).
#[derive(Debug, Clone, PartialEq)]
pub struct DrillInfo {
    pub object_ref: String,
    pub plated: bool,
    pub center: Point,
    /// Round drill diameter, or slot (width, length).
    pub diameter_um: Option<i64>,
    pub slot: Option<(i64, i64, i64)>, // (length_um, width_um, rotation_mdeg)
    pub bounds: Bounds,
}

/// A resolved pad endpoint (for connectivity and the ratsnest).
#[derive(Debug, Clone, PartialEq)]
pub struct PadEndpoint {
    pub object_ref: String,
    pub part_id: String,
    pub pad_number: String,
    pub pin_number: Option<String>,
    pub net_id: Option<String>,
    pub center: Point,
    pub kind: String,
}

/// A resolved mask opening (for mask DRC).
#[derive(Debug, Clone, PartialEq)]
pub struct MaskOpening {
    pub object_ref: String,
    pub layer: String,
    pub shape: Shape,
    pub bounds: Bounds,
}

/// A resolved silk graphic stroke (for silk DRC).
#[derive(Debug, Clone, PartialEq)]
pub struct SilkGraphic {
    pub object_ref: String,
    pub layer: String,
    pub shape: Shape,
    pub width_um: Option<i64>,
    pub bounds: Bounds,
}

/// A resolved placement body for spatial queries.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementBody {
    pub part_id: String,
    pub side: String,
    pub bounds: Bounds,
    pub courtyard: Option<(String, Vec<Vec<Point>>, Bounds)>,
    pub graphics: Vec<(String, String, Bounds)>, // (object_ref, layer, bounds)
}

/// The complete resolved board model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoardModel {
    pub project_id: String,
    pub revision: u64,
    pub stackup: Vec<String>,
    pub copper: Vec<ConductiveObject>,
    pub drills: Vec<DrillInfo>,
    pub pads: Vec<PadEndpoint>,
    pub traces: Vec<ResolvedTrace>,
    pub vias: Vec<ResolvedVia>,
    pub regions: Vec<ResolvedRegion>,
    pub zone_intents: Vec<ResolvedZoneIntent>,
    pub mask_openings: Vec<MaskOpening>,
    pub silk_graphics: Vec<SilkGraphic>,
    pub placements: Vec<PlacementBody>,
    pub net_classes: Vec<NetClass>,
    pub outline_bounds: Bounds,
    /// Flattened outer contour rings (doubled), then cutout rings (doubled).
    pub outline_rings: Vec<Vec<Point>>,
    pub cutout_rings: Vec<Vec<Point>>,
}
