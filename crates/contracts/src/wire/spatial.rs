//! Spatial query and response wire types (mirrors `spatial.schema.json`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire::common::BoundsUm;

/// A spatial object kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpatialKind {
    Pad,
    Drill,
    Trace,
    Via,
    Region,
    ZoneIntent,
    Outline,
    Placement,
    Courtyard,
    Graphic,
}

impl SpatialKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SpatialKind::Pad => "pad",
            SpatialKind::Drill => "drill",
            SpatialKind::Trace => "trace",
            SpatialKind::Via => "via",
            SpatialKind::Region => "region",
            SpatialKind::ZoneIntent => "zone_intent",
            SpatialKind::Outline => "outline",
            SpatialKind::Placement => "placement",
            SpatialKind::Courtyard => "courtyard",
            SpatialKind::Graphic => "graphic",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "pad" => Some(SpatialKind::Pad),
            "drill" => Some(SpatialKind::Drill),
            "trace" => Some(SpatialKind::Trace),
            "via" => Some(SpatialKind::Via),
            "region" => Some(SpatialKind::Region),
            "zone_intent" => Some(SpatialKind::ZoneIntent),
            "outline" => Some(SpatialKind::Outline),
            "placement" => Some(SpatialKind::Placement),
            "courtyard" => Some(SpatialKind::Courtyard),
            "graphic" => Some(SpatialKind::Graphic),
            _ => None,
        }
    }
}

impl std::fmt::Display for SpatialKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A normalized spatial query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpatialQuery {
    pub bbox: BoundsUm,
    pub layers: Vec<String>,
    pub kinds: Vec<SpatialKind>,
    pub include_geometry: bool,
}

/// One spatial result object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpatialObject {
    pub object_ref: String,
    pub kind: SpatialKind,
    pub bounds: BoundsUm,
    pub layers: Vec<String>,
    pub net_id: Option<String>,
    pub geometry: Option<Value>,
}

/// The spatial query response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpatialResponse {
    pub project_id: String,
    pub revision: u64,
    pub query: SpatialQuery,
    pub objects: Vec<SpatialObject>,
}
