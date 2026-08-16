//! Rule-set wire types (mirrors `rules.schema.json`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopperRules {
    pub min_track_width_um: i64,
    pub min_clearance_um: i64,
    pub min_edge_clearance_um: i64,
    pub min_region_width_um: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViaRules {
    pub min_diameter_um: i64,
    pub min_drill_um: i64,
    pub min_annular_ring_um: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrillRules {
    pub min_pth_drill_um: i64,
    pub min_npth_drill_um: i64,
    pub min_slot_width_um: i64,
    pub min_hole_to_hole_um: i64,
    pub min_copper_to_hole_um: i64,
    pub min_hole_to_edge_um: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaskRules {
    pub min_sliver_um: i64,
    pub min_expansion_um: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SilkRules {
    pub min_width_um: i64,
    pub min_clearance_to_mask_um: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacementRules {
    pub courtyard_clearance_um: i64,
    pub component_to_edge_um: i64,
}

/// The complete rule set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSet {
    pub copper: CopperRules,
    pub vias: ViaRules,
    pub drills: DrillRules,
    pub mask: MaskRules,
    pub silk: SilkRules,
    pub placement: PlacementRules,
}
