//! Project snapshot wire types (mirrors `project-snapshot.schema.json` and the
//! `circuit`/`board`/`fab`/`layers` document schemas).
//!
//! Phase 2 only ever produces the empty snapshot shape. Collection members that
//! later phases will populate are therefore represented as opaque
//! [`serde_json::Value`] so that the empty representation (`[]`, `null`, frozen
//! scalars) round-trips byte-for-byte without committing to a data model that
//! does not exist yet.

use serde::{Deserialize, Serialize};
use serde_json::Value;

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
    pub parts: Vec<Value>,
    pub nets: Vec<Value>,
    pub no_connects: Vec<Value>,
    pub net_classes: Vec<Value>,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fab {
    pub parts: Vec<Value>,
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
