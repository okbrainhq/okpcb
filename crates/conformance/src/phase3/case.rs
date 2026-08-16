//! Phase 3 conformance case model.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The private Phase 3 capability enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase3Capability {
    Erc,
    WiringSvg,
}

impl Phase3Capability {
    pub fn as_str(self) -> &'static str {
        match self {
            Phase3Capability::Erc => "erc",
            Phase3Capability::WiringSvg => "wiring_svg",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "erc" => Some(Phase3Capability::Erc),
            "wiring_svg" => Some(Phase3Capability::WiringSvg),
            _ => None,
        }
    }
}

impl std::fmt::Display for Phase3Capability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One Phase 3 case document. ERC cases carry an `expect.erc` block; wiring
/// cases carry an `expected_svg` relative path.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Phase3Case {
    pub case_version: i64,
    pub id: String,
    pub kind: Phase3Capability,
    pub description: String,
    #[serde(default)]
    pub footprints: Vec<Value>,
    #[serde(default)]
    pub part_types: Vec<Value>,
    pub project: Value,
    /// ERC cases only.
    #[serde(default)]
    pub expect: Option<Value>,
    /// Wiring cases only: manifest-relative path to the expected SVG.
    #[serde(default)]
    pub expected_svg: Option<String>,
}
