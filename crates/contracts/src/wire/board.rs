//! Board document wire types (mirrors `board.schema.json`).

use serde::{Deserialize, Serialize};

use crate::wire::common::PointUm;
use crate::wire::copper::{ConductiveRegion, Trace, Via, ZoneIntent};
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

/// The copper collections (traces/vias/zone intents/regions).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Copper {
    pub traces: Vec<Trace>,
    pub vias: Vec<Via>,
    pub zone_intents: Vec<ZoneIntent>,
    pub regions: Vec<ConductiveRegion>,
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
