//! Phase 6 conformance case model.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The private Phase 6 capability enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase6Capability {
    BomCsv,
    CplCsv,
    JlcpcbTransform,
    GerberX2,
    Excellon2,
    FabParseBack,
    FabConnectivity,
    FabRules,
    FabDeterminism,
    MalformedRejection,
}

impl Phase6Capability {
    pub fn as_str(self) -> &'static str {
        match self {
            Phase6Capability::BomCsv => "bom_csv",
            Phase6Capability::CplCsv => "cpl_csv",
            Phase6Capability::JlcpcbTransform => "jlcpcb_transform",
            Phase6Capability::GerberX2 => "gerber_x2",
            Phase6Capability::Excellon2 => "excellon2",
            Phase6Capability::FabParseBack => "fab_parse_back",
            Phase6Capability::FabConnectivity => "fab_connectivity",
            Phase6Capability::FabRules => "fab_rules",
            Phase6Capability::FabDeterminism => "fab_determinism",
            Phase6Capability::MalformedRejection => "malformed_rejection",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "bom_csv" => Some(Phase6Capability::BomCsv),
            "cpl_csv" => Some(Phase6Capability::CplCsv),
            "jlcpcb_transform" => Some(Phase6Capability::JlcpcbTransform),
            "gerber_x2" => Some(Phase6Capability::GerberX2),
            "excellon2" => Some(Phase6Capability::Excellon2),
            "fab_parse_back" => Some(Phase6Capability::FabParseBack),
            "fab_connectivity" => Some(Phase6Capability::FabConnectivity),
            "fab_rules" => Some(Phase6Capability::FabRules),
            "fab_determinism" => Some(Phase6Capability::FabDeterminism),
            "malformed_rejection" => Some(Phase6Capability::MalformedRejection),
            _ => None,
        }
    }
}

impl std::fmt::Display for Phase6Capability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One Phase 6 case document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Phase6Case {
    pub case_version: i64,
    pub id: String,
    pub kind: Phase6Capability,
    pub description: String,
    #[serde(default)]
    pub project: Option<Value>,
    #[serde(default)]
    pub footprints: Vec<Value>,
    #[serde(default)]
    pub part_types: Vec<Value>,
    #[serde(default)]
    pub operations: Vec<Value>,
    /// Raw malformed input bytes (base64), for `malformed_rejection`.
    #[serde(default)]
    pub malformed: Option<String>,
    /// Expected JSON output.
    #[serde(default)]
    pub expect: Option<Value>,
}
