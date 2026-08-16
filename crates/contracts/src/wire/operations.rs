//! Operation and envelope wire types (mirrors `operations.schema.json` and
//! `operation-envelope.schema.json`).
//!
//! [`Operation`] is an exhaustive discriminated union of every frozen v1
//! operation. There is deliberately **no** catch-all variant: an unknown
//! discriminator fails JSON Schema validation before deserialization, while a
//! known-but-deferred discriminator reaches [`Operation::kind`] and is rejected
//! as `SEMANTIC_INVALID` by the reducer.
//!
//! The eleven Phase 3 circuit/asset operations carry typed payloads; the
//! still-deferred Phase 4+ operations carry opaque [`serde_json::Value`].

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire::circuit::{CircuitPart, Net, NetClass};
use crate::wire::common::{AssetRef, PinRef};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Operation {
    SetProjectName {
        name: String,
    },
    AddPart {
        part: CircuitPart,
    },
    UpdatePart {
        part_id: String,
        reference: String,
        value: String,
    },
    RemovePart {
        part_id: String,
    },
    MigratePartAsset {
        part_id: String,
        part_type: AssetRef,
        package_variant_id: String,
    },
    AddNet {
        net: Net,
    },
    UpdateNet {
        net: Net,
    },
    RemoveNet {
        net_id: String,
    },
    SetNoConnect {
        pin: PinRef,
        present: bool,
    },
    AddNetClass {
        net_class: NetClass,
    },
    UpdateNetClass {
        net_class: NetClass,
    },
    RemoveNetClass {
        net_class_id: String,
    },
    SetOutline {
        outline: Value,
    },
    SetStackup {
        stackup: Value,
    },
    SetRules {
        rules: Value,
    },
    PlacePart {
        part_id: String,
        position: Value,
        rotation_mdeg: i64,
        side: String,
    },
    MovePart {
        part_id: String,
        position: Value,
    },
    RotatePart {
        part_id: String,
        rotation_mdeg: i64,
    },
    FlipPart {
        part_id: String,
        side: String,
    },
    UnplacePart {
        part_id: String,
    },
    SetFabPart {
        fab_part: Value,
    },
    SetFabProfile {
        profile: String,
    },
    AddTrace {
        trace: Value,
    },
    UpdateTrace {
        trace: Value,
    },
    RemoveTrace {
        trace_id: String,
    },
    AddVia {
        via: Value,
    },
    UpdateVia {
        via: Value,
    },
    RemoveVia {
        via_id: String,
    },
    AddZoneIntent {
        zone_intent: Value,
    },
    UpdateZoneIntent {
        zone_intent: Value,
    },
    RemoveZoneIntent {
        zone_intent_id: String,
    },
    AddRegion {
        region: Value,
    },
    UpdateRegion {
        region: Value,
    },
    RemoveRegion {
        region_id: String,
    },
}

impl Operation {
    /// The canonical snake_case discriminator token for this operation.
    pub fn kind(&self) -> &'static str {
        match self {
            Operation::SetProjectName { .. } => "set_project_name",
            Operation::AddPart { .. } => "add_part",
            Operation::UpdatePart { .. } => "update_part",
            Operation::RemovePart { .. } => "remove_part",
            Operation::MigratePartAsset { .. } => "migrate_part_asset",
            Operation::AddNet { .. } => "add_net",
            Operation::UpdateNet { .. } => "update_net",
            Operation::RemoveNet { .. } => "remove_net",
            Operation::SetNoConnect { .. } => "set_no_connect",
            Operation::AddNetClass { .. } => "add_net_class",
            Operation::UpdateNetClass { .. } => "update_net_class",
            Operation::RemoveNetClass { .. } => "remove_net_class",
            Operation::SetOutline { .. } => "set_outline",
            Operation::SetStackup { .. } => "set_stackup",
            Operation::SetRules { .. } => "set_rules",
            Operation::PlacePart { .. } => "place_part",
            Operation::MovePart { .. } => "move_part",
            Operation::RotatePart { .. } => "rotate_part",
            Operation::FlipPart { .. } => "flip_part",
            Operation::UnplacePart { .. } => "unplace_part",
            Operation::SetFabPart { .. } => "set_fab_part",
            Operation::SetFabProfile { .. } => "set_fab_profile",
            Operation::AddTrace { .. } => "add_trace",
            Operation::UpdateTrace { .. } => "update_trace",
            Operation::RemoveTrace { .. } => "remove_trace",
            Operation::AddVia { .. } => "add_via",
            Operation::UpdateVia { .. } => "update_via",
            Operation::RemoveVia { .. } => "remove_via",
            Operation::AddZoneIntent { .. } => "add_zone_intent",
            Operation::UpdateZoneIntent { .. } => "update_zone_intent",
            Operation::RemoveZoneIntent { .. } => "remove_zone_intent",
            Operation::AddRegion { .. } => "add_region",
            Operation::UpdateRegion { .. } => "update_region",
            Operation::RemoveRegion { .. } => "remove_region",
        }
    }

    /// True when this operation is part of the frozen deferred (Phase 4+) set
    /// and is therefore still rejected by the Phase 3 reducer.
    pub fn is_deferred(&self) -> bool {
        matches!(
            self,
            Operation::SetOutline { .. }
                | Operation::SetStackup { .. }
                | Operation::SetRules { .. }
                | Operation::PlacePart { .. }
                | Operation::MovePart { .. }
                | Operation::RotatePart { .. }
                | Operation::FlipPart { .. }
                | Operation::UnplacePart { .. }
                | Operation::SetFabPart { .. }
                | Operation::SetFabProfile { .. }
                | Operation::AddTrace { .. }
                | Operation::UpdateTrace { .. }
                | Operation::RemoveTrace { .. }
                | Operation::AddVia { .. }
                | Operation::UpdateVia { .. }
                | Operation::RemoveVia { .. }
                | Operation::AddZoneIntent { .. }
                | Operation::UpdateZoneIntent { .. }
                | Operation::RemoveZoneIntent { .. }
                | Operation::AddRegion { .. }
                | Operation::UpdateRegion { .. }
                | Operation::RemoveRegion { .. }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OperationEnvelope {
    pub op_id: String,
    pub author: String,
    pub expected_revision: u64,
    pub strict_drc: bool,
    pub operations: Vec<Operation>,
}
