//! Effective DRC rule resolution (§9.1): global rules combined with net-class
//! minima.

use std::collections::HashMap;

use okpcb_contracts::wire::{Net, NetClass, RuleSet};

/// Resolved effective rules for a project.
#[derive(Debug, Clone)]
pub struct EffectiveRules {
    pub min_track_width_um: i64,
    pub min_clearance_um: i64,
    pub min_edge_clearance_um: i64,
    pub min_region_width_um: i64,
    pub min_via_diameter_um: i64,
    pub min_via_drill_um: i64,
    pub min_annular_ring_um: i64,
    pub min_pth_drill_um: i64,
    pub min_npth_drill_um: i64,
    pub min_slot_width_um: i64,
    pub min_hole_to_hole_um: i64,
    pub min_copper_to_hole_um: i64,
    pub min_hole_to_edge_um: i64,
    pub min_mask_sliver_um: i64,
    pub min_mask_expansion_um: i64,
    pub min_silk_width_um: i64,
    pub min_silk_to_mask_um: i64,
    /// net_id -> NetClass
    pub net_classes: HashMap<String, NetClass>,
}

impl EffectiveRules {
    pub fn from(rules: &RuleSet, nets: &[Net], net_classes: &[NetClass]) -> Self {
        let mut by_net = HashMap::new();
        for net in nets {
            if let Some(nc) = net_classes.iter().find(|c| c.id == net.net_class_id) {
                by_net.insert(net.id.clone(), nc.clone());
            }
        }
        Self {
            min_track_width_um: rules.copper.min_track_width_um,
            min_clearance_um: rules.copper.min_clearance_um,
            min_edge_clearance_um: rules.copper.min_edge_clearance_um,
            min_region_width_um: rules.copper.min_region_width_um,
            min_via_diameter_um: rules.vias.min_diameter_um,
            min_via_drill_um: rules.vias.min_drill_um,
            min_annular_ring_um: rules.vias.min_annular_ring_um,
            min_pth_drill_um: rules.drills.min_pth_drill_um,
            min_npth_drill_um: rules.drills.min_npth_drill_um,
            min_slot_width_um: rules.drills.min_slot_width_um,
            min_hole_to_hole_um: rules.drills.min_hole_to_hole_um,
            min_copper_to_hole_um: rules.drills.min_copper_to_hole_um,
            min_hole_to_edge_um: rules.drills.min_hole_to_edge_um,
            min_mask_sliver_um: rules.mask.min_sliver_um,
            min_mask_expansion_um: rules.mask.min_expansion_um,
            min_silk_width_um: rules.silk.min_width_um,
            min_silk_to_mask_um: rules.silk.min_clearance_to_mask_um,
            net_classes: by_net,
        }
    }

    /// The required track width for a net.
    pub fn required_track_width(&self, net_id: Option<&str>) -> i64 {
        let class = net_id.and_then(|n| self.net_classes.get(n));
        let mut req = self.min_track_width_um;
        if let Some(c) = class {
            req = req.max(c.track_width_um);
        }
        req
    }

    /// The required clearance between two nets.
    pub fn required_clearance(&self, a: Option<&str>, b: Option<&str>) -> i64 {
        let mut req = self.min_clearance_um;
        if let Some(c) = a.and_then(|n| self.net_classes.get(n)) {
            req = req.max(c.clearance_um);
        }
        if let Some(c) = b.and_then(|n| self.net_classes.get(n)) {
            req = req.max(c.clearance_um);
        }
        req
    }

    /// The required via diameter for a net.
    pub fn required_via_diameter(&self, net_id: Option<&str>) -> i64 {
        let mut req = self.min_via_diameter_um;
        if let Some(c) = net_id.and_then(|n| self.net_classes.get(n)) {
            req = req.max(c.via_diameter_um);
        }
        req
    }

    /// The required via drill for a net.
    pub fn required_via_drill(&self, net_id: Option<&str>) -> i64 {
        let mut req = self.min_via_drill_um.max(self.min_pth_drill_um);
        if let Some(c) = net_id.and_then(|n| self.net_classes.get(n)) {
            req = req.max(c.via_drill_um);
        }
        req
    }
}
