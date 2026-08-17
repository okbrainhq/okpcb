//! Copper geometry wire types (mirrors `copper.schema.json`): traces, vias,
//! zone intents, and conductive regions.

use serde::{Deserialize, Serialize};

use crate::wire::common::PointUm;
use crate::wire::geometry::{LineOrArcSegment, PolygonUm, RingUm};

/// A routed trace: a polyline/arc path with a width, on one copper layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trace {
    pub id: String,
    pub net_id: String,
    pub layer: String,
    pub width_um: i64,
    pub start: PointUm,
    pub path: Vec<LineOrArcSegment>,
}

/// A through via: one plated barrel spanning `F.Cu`..`B.Cu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Via {
    pub id: String,
    pub net_id: String,
    pub position: PointUm,
    pub diameter_um: i64,
    pub drill_um: i64,
    pub span: Vec<String>,
}

/// Zone thermal-relief policy (`copper.schema.json#/$defs/ZoneThermal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum ZoneThermal {
    Solid,
    Thermal {
        spoke_count: i64,
        spoke_width_um: i64,
        gap_um: i64,
        angle_offset_mdeg: i64,
    },
}

/// Zone intent: non-conductive metadata describing a desired plane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneIntent {
    pub id: String,
    pub net_id: String,
    pub layer: String,
    pub boundary: PolygonUm,
    pub clearance_um: i64,
    pub priority: i64,
    pub thermal: ZoneThermal,
}

/// A conductive region: an outer ring plus optional hole rings of final copper.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConductiveRegion {
    pub id: String,
    pub zone_intent_id: Option<String>,
    pub net_id: String,
    pub layer: String,
    pub rings: Vec<RingUm>,
}

/// A candidate copper object (trace, via, or region).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CandidateCopper {
    Trace(Trace),
    Via(Via),
    Region(ConductiveRegion),
}

impl CandidateCopper {
    /// The candidate's stable id.
    pub fn id(&self) -> &str {
        match self {
            CandidateCopper::Trace(t) => &t.id,
            CandidateCopper::Via(v) => &v.id,
            CandidateCopper::Region(r) => &r.id,
        }
    }
}
