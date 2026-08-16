//! Board document wire types (mirrors `board.schema.json`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire::common::PointUm;
use crate::wire::geometry::BoardOutline;
use crate::wire::layers::Stackup;
use crate::wire::rules::RuleSet;

/// A component placement: position, rotation, and side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    pub part_id: String,
    pub position: PointUm,
    pub rotation_mdeg: i64,
    pub side: String,
}

/// The copper collections (traces/vias/zone intents/regions). Phase 4 does not
/// author copper, so these remain opaque values until Phase 5+.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Copper {
    pub traces: Vec<Value>,
    pub vias: Vec<Value>,
    pub zone_intents: Vec<Value>,
    pub regions: Vec<Value>,
}

/// The board document: outline, stackup, placements, copper, and rules.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    pub outline: BoardOutline,
    pub stackup: Stackup,
    pub placements: Vec<Placement>,
    pub copper: Copper,
    pub rules: Option<RuleSet>,
}
