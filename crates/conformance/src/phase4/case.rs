//! Phase 4 conformance case model.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The private Phase 4 capability enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase4Capability {
    FootprintGeometry,
    OutlineGeometry,
    BoardOperations,
    BoardSvg,
}

impl Phase4Capability {
    pub fn as_str(self) -> &'static str {
        match self {
            Phase4Capability::FootprintGeometry => "footprint_geometry",
            Phase4Capability::OutlineGeometry => "outline_geometry",
            Phase4Capability::BoardOperations => "board_operations",
            Phase4Capability::BoardSvg => "board_svg",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "footprint_geometry" => Some(Phase4Capability::FootprintGeometry),
            "outline_geometry" => Some(Phase4Capability::OutlineGeometry),
            "board_operations" => Some(Phase4Capability::BoardOperations),
            "board_svg" => Some(Phase4Capability::BoardSvg),
            _ => None,
        }
    }
}

impl std::fmt::Display for Phase4Capability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One Phase 4 case document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Phase4Case {
    pub case_version: i64,
    pub id: String,
    pub kind: Phase4Capability,
    pub description: String,
    #[serde(default)]
    pub footprint: Option<Value>,
    #[serde(default)]
    pub placement: Option<Value>,
    #[serde(default)]
    pub stackup: Option<Value>,
    #[serde(default)]
    pub outline: Option<Value>,
    #[serde(default)]
    pub footprints: Vec<Value>,
    #[serde(default)]
    pub part_types: Vec<Value>,
    #[serde(default)]
    pub project: Option<Value>,
    /// Operation envelopes applied to build the board/state.
    #[serde(default)]
    pub operations: Vec<Value>,
    /// Expected JSON output (geometry/outline/board cases).
    #[serde(default)]
    pub expect: Option<Value>,
    /// SVG cases only: manifest-relative path to the expected SVG.
    #[serde(default)]
    pub expected_svg: Option<String>,
}
