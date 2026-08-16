//! Project snapshot wire types (mirrors `project-snapshot.schema.json` and the
//! `circuit`/`board`/`fab` document schemas).

use serde::{Deserialize, Serialize};

use crate::wire::circuit::{CircuitPart, Net, NetClass};
use crate::wire::common::PinRef;

pub use crate::wire::board::{Board, Copper, Placement};
pub use crate::wire::geometry::BoardOutline;
pub use crate::wire::layers::Stackup;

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
