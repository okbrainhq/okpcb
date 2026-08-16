//! Footprint and pad wire types (mirrors `footprint.schema.json`).

use serde::{Deserialize, Serialize};

use crate::wire::common::PointUm;
use crate::wire::geometry::{Graphic, PadShape, PolygonUm};

/// Pad copper connectivity: surface (one side-relative/absolute layer) or a
/// through span from `F.Cu` to `B.Cu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum PadCopper {
    Surface {
        layer: String,
    },
    Span {
        from_layer: String,
        to_layer: String,
    },
}

/// A drill owned by a pad: round or slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Drill {
    Round {
        diameter_um: i64,
        offset: PointUm,
    },
    Slot {
        length_um: i64,
        width_um: i64,
        rotation_mdeg: i64,
        offset: PointUm,
    },
}

/// A thermal-relief override for a pad (present exactly when
/// `zone_connect == "thermal"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThermalOverride {
    pub spoke_count: i64,
    pub spoke_width_um: i64,
    pub gap_um: i64,
    pub angle_offset_mdeg: i64,
}

/// A per-layer shape override for a pad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerShapeOverride {
    pub layer: String,
    pub shape: PadShape,
}

/// A footprint pad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pad {
    pub number: String,
    pub kind: String,
    pub at: PointUm,
    pub rotation_mdeg: i64,
    pub shape: PadShape,
    pub copper: Option<PadCopper>,
    pub mask_layers: Vec<String>,
    pub paste_layers: Vec<String>,
    pub mask_expansion_um: i64,
    pub paste_expansion_um: i64,
    pub layer_shape_overrides: Vec<LayerShapeOverride>,
    pub drill: Option<Drill>,
    pub zone_connect: String,
    pub thermal: Option<ThermalOverride>,
}

/// An immutable footprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Footprint {
    pub id: String,
    pub version: u64,
    pub digest: String,
    pub name: String,
    pub origin: PointUm,
    pub pads: Vec<Pad>,
    pub graphics: Vec<Graphic>,
    pub courtyard: Option<PolygonUm>,
}
