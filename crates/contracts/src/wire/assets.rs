//! Immutable asset wire types (mirrors `part-type.schema.json`,
//! `package-binding.schema.json`, and `footprint.schema.json`).
//!
//! Footprint pad/graphic/courtyard geometry is carried opaquely as
//! [`serde_json::Value`]: Phase 3 only reads pad numbers, kinds, and copper
//! presence for binding resolution and ERC. The whole footprint still
//! round-trips byte-for-byte through the frozen schema.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire::common::AssetRef;

/// A logical pin on a part type (`part-type.schema.json#/$defs/Pin`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pin {
    pub number: String,
    pub name: String,
    #[serde(rename = "type")]
    pub pin_type: String,
}

/// A symbol unit grouping logical pins (`part-type.schema.json#/$defs/SymbolUnit`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolUnit {
    pub id: String,
    pub name: Option<String>,
    pub pin_numbers: Vec<String>,
}

/// One pin→pads mapping entry (`package-binding.schema.json#/$defs/PinPadMap`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinPadMap {
    pub pin_number: String,
    pub pad_numbers: Vec<String>,
}

/// A package binding embedded in a part type
/// (`package-binding.schema.json#/$defs/PackageBinding`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageBinding {
    pub id: String,
    pub name: Option<String>,
    pub footprint: AssetRef,
    pub pin_pad_map: Vec<PinPadMap>,
}

/// An immutable part type (`part-type.schema.json#/$defs/PartType`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartType {
    pub id: String,
    pub version: u64,
    pub digest: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub pins: Vec<Pin>,
    pub symbol_units: Vec<SymbolUnit>,
    pub package_variants: Vec<PackageBinding>,
}

/// A 2-D point in micrometres (`common.schema.json#/$defs/PointUm`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PointUm {
    pub x_um: i64,
    pub y_um: i64,
}

/// An immutable footprint (`footprint.schema.json#/$defs/Footprint`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Footprint {
    pub id: String,
    pub version: u64,
    pub digest: String,
    pub name: String,
    pub origin: PointUm,
    pub pads: Vec<Value>,
    pub graphics: Vec<Value>,
    pub courtyard: Option<Value>,
}
