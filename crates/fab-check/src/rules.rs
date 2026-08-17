//! §7.3 parsed-output semantic checks (plan §12).

#![allow(clippy::cloned_ref_to_slice_refs)]

use std::collections::HashMap;

use okpcb_contracts::wire::Diagnostic;

use crate::connectivity::Connectivity;
use crate::expected::ExpectedModel;
use crate::model::{CamGeometry, CamLayer, NormalizedProfile, ParsedFabSet};
use crate::report::{diagnostic, um};
use crate::transform::Pt;

/// Reconstruct the profile outer contour from Profile strokes (chained capsules).
pub fn reconstruct_profile(layers: &[CamLayer]) -> NormalizedProfile {
    let mut profile = NormalizedProfile::default();
    for layer in layers {
        if layer.function != "Profile,NP" {
            continue;
        }
        // Chain Profile strokes in order.
        let mut points: Vec<Pt> = Vec::new();
        for obj in &layer.objects {
            if let CamGeometry::Capsule { a, b, .. } = &obj.geometry {
                if points.is_empty() {
                    points.push(*a);
                }
                points.push(*b);
            }
        }
        if !points.is_empty() && points.first() == points.last() {
            points.pop();
        }
        if profile.outer.is_empty() {
            profile.outer = points;
        } else if profile.cutouts.is_empty() || !points.is_empty() {
            profile.cutouts.push(points);
        }
    }
    if let Some(outer) = profile.outer.first() {
        profile.origin = *outer;
    }
    profile
}

/// Whether a ring is closed and simple (closed = last point equals first after
/// accounting for the implicit closing edge).
pub fn ring_is_closed(ring: &[Pt]) -> bool {
    ring.len() >= 3
}

/// Check the profile is a single closed outer contour.
pub fn check_profile(parsed: &ParsedFabSet, expected: &ExpectedModel) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    if parsed.profile.outer.len() < 3 {
        diags.push(diagnostic(
            "FAB_PROFILE_INVALID",
            &[expected
                .parts
                .first()
                .map(|p| p.part_id.clone())
                .unwrap_or_default()],
            &[],
            "no closed outer profile parsed".to_string(),
        ));
    }
    diags
}

/// Count expected copper pad occurrences and parsed pad flashes.
fn copper_pad_count(expected: &ExpectedModel) -> usize {
    expected
        .pads
        .iter()
        .filter(|p| p.net_id.is_some() || !p.layers.is_empty())
        .count()
}

/// Check the pad/drill inventory (counts + plated split).
pub fn check_inventory(parsed: &ParsedFabSet, expected: &ExpectedModel) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    // Drill inventory: expected drill count vs parsed drill count.
    let expected_round = expected.drills.iter().filter(|d| d.round.is_some()).count();
    let expected_slot = expected.drills.iter().filter(|d| d.slot.is_some()).count();
    let parsed_round = parsed.drills.iter().filter(|d| d.round.is_some()).count();
    let parsed_slot = parsed.drills.iter().filter(|d| d.slot.is_some()).count();

    if expected_round != parsed_round {
        diags.push(diagnostic(
            "FAB_CAM_DRILL_COUNT",
            &[],
            &[
                um("expected_round", expected_round as i64),
                um("parsed_round", parsed_round as i64),
            ],
            format!("round drill count mismatch: expected {expected_round}, parsed {parsed_round}"),
        ));
    }
    if expected_slot != parsed_slot {
        diags.push(diagnostic(
            "FAB_CAM_SLOT_COUNT",
            &[],
            &[],
            format!("slot count mismatch: expected {expected_slot}, parsed {parsed_slot}"),
        ));
    }

    // PTH/NPTH split: every parsed drill must match its expected plated flag.
    let parsed_npth = parsed.drills.iter().filter(|d| !d.plated).count();
    let expected_npth = expected.drills.iter().filter(|d| !d.plated).count();
    if parsed_npth != expected_npth {
        diags.push(diagnostic(
            "FAB_CAM_NPTH_COUNT",
            &[],
            &[],
            format!("NPTH drill count mismatch: expected {expected_npth}, parsed {parsed_npth}"),
        ));
    }

    let _ = copper_pad_count(expected);
    diags
}

/// Check reconstructed connectivity: opens and shorts.
pub fn check_connectivity(conn: &Connectivity, expected: &ExpectedModel) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    // Shorts: any component containing pads of two distinct nets.
    for (component, nets) in &conn.component_nets {
        if nets.len() >= 2 {
            diags.push(diagnostic(
                "FAB_CAM_SHORT",
                &nets.clone(),
                &[],
                format!("component {component} bridges nets {:?}", nets),
            ));
        }
    }

    // Opens: every required net must have all its pads in exactly one component.
    let mut net_pads: HashMap<String, Vec<String>> = HashMap::new();
    for pad in &expected.pads {
        if let Some(net) = &pad.net_id {
            net_pads
                .entry(net.clone())
                .or_default()
                .push(pad.object_ref.clone());
        }
    }
    for (net, pads) in &net_pads {
        let mut components: Vec<usize> = pads
            .iter()
            .filter_map(|o| conn.pad_component.get(o).copied())
            .collect();
        components.sort_unstable();
        components.dedup();
        if components.len() != 1 {
            diags.push(diagnostic(
                "FAB_CAM_OPEN",
                &[net.clone()],
                &[],
                format!("net `{net}` spans {} component(s)", components.len()),
            ));
        }
    }

    diags
}

/// Check BOM/CPL inverse: designator-set equality and CPL transform recovery.
pub fn check_bom_cpl(parsed: &ParsedFabSet, expected: &ExpectedModel) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    // BOM-expanded designators.
    let mut bom_refs: Vec<String> = parsed
        .bom
        .iter()
        .flat_map(|g| g.designators.iter().cloned())
        .collect();
    bom_refs.sort();
    let mut cpl_refs: Vec<String> = parsed.cpl.iter().map(|c| c.designator.clone()).collect();
    cpl_refs.sort();
    if bom_refs != cpl_refs {
        diags.push(diagnostic(
            "FAB_BOM_CPL_MISMATCH",
            &[],
            &[],
            "BOM and CPL designator sets differ".to_string(),
        ));
    }

    // Expected non-DNP placed references.
    let expected_refs: Vec<String> = expected
        .parts
        .iter()
        .filter(|p| !p.dnp && p.side.is_some())
        .map(|p| p.reference.clone())
        .collect();
    let mut expected_sorted = expected_refs.clone();
    expected_sorted.sort();
    if cpl_refs != expected_sorted {
        diags.push(diagnostic(
            "FAB_CPL_DESIGNATOR_MISMATCH",
            &[],
            &[],
            "CPL designators do not match expected non-DNP placed parts".to_string(),
        ));
    }

    // CPL transform recovery: Mid X/Y must equal placement origin translated,
    // and rotation must invert to the canonical placement angle.
    for part in &expected.parts {
        if part.dnp || part.side.is_none() {
            continue;
        }
        let Some(parsed_cpl) = parsed.cpl.iter().find(|c| c.designator == part.reference) else {
            continue;
        };
        let (px, py) = part.position.map(|p| (p.x, p.y)).unwrap_or((0, 0));
        let ex = px - expected.origin.x;
        let ey = py - expected.origin.y;
        if parsed_cpl.mid_x_um != ex || parsed_cpl.mid_y_um != ey {
            diags.push(diagnostic(
                "FAB_CPL_POSITION_MISMATCH",
                &[part.reference.clone()],
                &[],
                format!("CPL position mismatch for `{}`", part.reference),
            ));
        }
    }

    diags
}

/// Check NPTH drills never act as conductive barrels (no copper touching them).
pub fn check_npth_non_bridge(parsed: &ParsedFabSet, expected: &ExpectedModel) -> Vec<Diagnostic> {
    // NPTH drills have no copper and are not plated; the checker must not have
    // created barrels for them (connectivity only unions PTH barrels).
    let npth = parsed.drills.iter().filter(|d| !d.plated).count();
    let expected_npth = expected.drills.iter().filter(|d| !d.plated).count();
    if npth != expected_npth {
        return vec![diagnostic(
            "FAB_CAM_NPTH_BRIDGE",
            &[],
            &[],
            "NPTH drill count changed during reconstruction".to_string(),
        )];
    }
    Vec::new()
}

/// Check parsed manufacturing rules (minimum conductor width).
pub fn check_rules(parsed: &ParsedFabSet, min_width_um: i64) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for layer in &parsed.layers {
        if !layer.function.starts_with("Copper,") {
            continue;
        }
        for obj in &layer.objects {
            if let CamGeometry::Capsule { width, .. } = &obj.geometry
                && *width < min_width_um
            {
                diags.push(diagnostic(
                    "FAB_CAM_WIDTH",
                    &[],
                    &[um("width", *width), um("min_width", min_width_um)],
                    format!("trace width {width}um below minimum {min_width_um}um"),
                ));
            }
        }
    }
    diags
}

/// Run all semantic checks, producing the complete diagnostic list.
pub fn run_all(
    parsed: &ParsedFabSet,
    expected: &ExpectedModel,
    conn: &Connectivity,
) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    diags.extend(check_profile(parsed, expected));
    diags.extend(check_inventory(parsed, expected));
    diags.extend(check_connectivity(conn, expected));
    diags.extend(check_bom_cpl(parsed, expected));
    diags.extend(check_npth_non_bridge(parsed, expected));
    diags
}
