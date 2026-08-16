//! Immutable asset wire types (mirrors `part-type.schema.json`,
//! `package-binding.schema.json`, and `footprint.schema.json`).

use serde::{Deserialize, Serialize};

use crate::wire::common::AssetRef;
pub use crate::wire::common::PointUm;
pub use crate::wire::footprint::Footprint;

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
