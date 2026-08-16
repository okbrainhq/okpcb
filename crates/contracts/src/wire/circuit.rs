//! Logical circuit wire types (mirrors `circuit.schema.json`).

use serde::{Deserialize, Serialize};

use crate::wire::common::{AssetRef, PinRef};

/// A circuit part instance (`circuit.schema.json#/$defs/CircuitPart`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CircuitPart {
    pub id: String,
    pub reference: String,
    pub value: String,
    pub part_type: AssetRef,
    pub package_variant_id: String,
}

/// A net (`circuit.schema.json#/$defs/Net`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Net {
    pub id: String,
    pub name: String,
    pub net_class_id: String,
    pub pins: Vec<PinRef>,
}

/// A net class (`circuit.schema.json#/$defs/NetClass`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetClass {
    pub id: String,
    pub track_width_um: i64,
    pub clearance_um: i64,
    pub via_diameter_um: i64,
    pub via_drill_um: i64,
    pub layer_preference: Vec<String>,
}
