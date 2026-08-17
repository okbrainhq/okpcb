//! Phase 5 conformance case model.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The private Phase 5 capability enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase5Capability {
    CopperOperations,
    GeometryOverlap,
    SpatialQuery,
    ClearanceQuery,
    Connectivity,
    Ratsnest,
    Drc,
    CandidateCheck,
    ZoneRegionSemantics,
}

impl Phase5Capability {
    pub fn as_str(self) -> &'static str {
        match self {
            Phase5Capability::CopperOperations => "copper_operations",
            Phase5Capability::GeometryOverlap => "geometry_overlap",
            Phase5Capability::SpatialQuery => "spatial_query",
            Phase5Capability::ClearanceQuery => "clearance_query",
            Phase5Capability::Connectivity => "connectivity",
            Phase5Capability::Ratsnest => "ratsnest",
            Phase5Capability::Drc => "drc",
            Phase5Capability::CandidateCheck => "candidate_check",
            Phase5Capability::ZoneRegionSemantics => "zone_region_semantics",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "copper_operations" => Some(Phase5Capability::CopperOperations),
            "geometry_overlap" => Some(Phase5Capability::GeometryOverlap),
            "spatial_query" => Some(Phase5Capability::SpatialQuery),
            "clearance_query" => Some(Phase5Capability::ClearanceQuery),
            "connectivity" => Some(Phase5Capability::Connectivity),
            "ratsnest" => Some(Phase5Capability::Ratsnest),
            "drc" => Some(Phase5Capability::Drc),
            "candidate_check" => Some(Phase5Capability::CandidateCheck),
            "zone_region_semantics" => Some(Phase5Capability::ZoneRegionSemantics),
            _ => None,
        }
    }
}

impl std::fmt::Display for Phase5Capability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One Phase 5 case document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Phase5Case {
    pub case_version: i64,
    pub id: String,
    pub kind: Phase5Capability,
    pub description: String,
    #[serde(default)]
    pub project: Option<Value>,
    #[serde(default)]
    pub footprints: Vec<Value>,
    #[serde(default)]
    pub part_types: Vec<Value>,
    #[serde(default)]
    pub operations: Vec<Value>,
    #[serde(default)]
    pub net_id: Option<String>,
    #[serde(default)]
    pub query: Option<Value>,
    #[serde(default)]
    pub probe: Option<Value>,
    #[serde(default)]
    pub layers: Vec<String>,
    #[serde(default)]
    pub required_clearance_um: Option<i64>,
    #[serde(default)]
    pub ignore_objects: Vec<String>,
    #[serde(default)]
    pub candidates: Option<Value>,
    #[serde(default)]
    pub shape_a: Option<Value>,
    #[serde(default)]
    pub shape_b: Option<Value>,
    /// Expected JSON output.
    #[serde(default)]
    pub expect: Option<Value>,
}
