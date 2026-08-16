//! Project snapshot wire types (mirrors `project-snapshot.schema.json` and the
//! `circuit`/`board`/`fab` document schemas).
//!
//! The logical circuit and fab part collections are typed as of Phase 3; board
//! geometry (placements, copper) remains opaque [`serde_json::Value`] until the
//! later phases that populate it.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire::circuit::{CircuitPart, Net, NetClass};
use crate::wire::common::PinRef;

/// Frozen coordinate-system constants (see `project-snapshot.schema.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoordinateSystem {
    pub linear_unit: String,
    pub angle_unit: String,
    pub x_axis: String,
    pub y_axis: String,
    pub positive_rotation: String,
    pub bottom_transform: String,
}

impl Default for CoordinateSystem {
    fn default() -> Self {
        Self {
            linear_unit: "um".to_string(),
            angle_unit: "mdeg".to_string(),
            x_axis: "right".to_string(),
            y_axis: "up".to_string(),
            positive_rotation: "counter_clockwise_front_view".to_string(),
            bottom_transform: "mirror_local_x_then_rotate".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Circuit {
    pub parts: Vec<CircuitPart>,
    pub nets: Vec<Net>,
    pub no_connects: Vec<PinRef>,
    pub net_classes: Vec<NetClass>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BoardOutline {
    pub contours: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stackup {
    pub board_thickness_um: u64,
    pub layers: Vec<Value>,
}

impl Default for Stackup {
    fn default() -> Self {
        Self {
            board_thickness_um: 1600,
            layers: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Copper {
    pub traces: Vec<Value>,
    pub vias: Vec<Value>,
    pub zone_intents: Vec<Value>,
    pub regions: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Board {
    pub outline: BoardOutline,
    pub stackup: Stackup,
    pub placements: Vec<Value>,
    pub copper: Copper,
    pub rules: Option<Value>,
}

/// A fabrication/assembly row for one part (`fab.schema.json#/$defs/FabPart`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FabPart {
    pub part_id: String,
    pub lcsc_part: Option<String>,
    pub dnp: bool,
    pub rotation_offset_mdeg: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fab {
    pub parts: Vec<FabPart>,
    pub profile: String,
}

impl Default for Fab {
    fn default() -> Self {
        Self {
            parts: Vec::new(),
            profile: "jlcpcb".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectSnapshot {
    pub id: String,
    pub schema_version: u64,
    pub revision: u64,
    pub name: String,
    pub coordinate_system: CoordinateSystem,
    pub circuit: Circuit,
    pub board: Board,
    pub fab: Fab,
}
