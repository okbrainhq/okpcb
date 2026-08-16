//! Placement checks (plan §8.3). Phase 4 computes placement bounds and flags
//! unplaced parts and placements that leave the board outline. Courtyard
//! overlap and clearance enforcement remain coarse (AABB) in Phase 4.

use okpcb_contracts::wire::{CheckSection, ProjectSnapshot};

use crate::assets::catalog::AssetCatalog;
use crate::board::operations::resolve_part_footprint;
use crate::checks::diagnostic::build_diagnostic;
use crate::circuit::index::find_part;
use crate::footprint::resolver::resolve_footprint;
use crate::units::Bounds;

/// Evaluate the placement checks section.
pub fn evaluate_placement(snapshot: &ProjectSnapshot, assets: &AssetCatalog) -> CheckSection {
    let stackup = snapshot.board.stackup.layer_names();

    let mut outline_bounds = Bounds::empty();
    for contour in &snapshot.board.outline.contours {
        if contour.kind == "outer" {
            let pts = crate::board::outline::flatten_contour(contour);
            for p in pts {
                outline_bounds = outline_bounds.union(&Bounds::from_point(p));
            }
        }
    }

    let mut placed = std::collections::BTreeSet::new();
    let mut errors: Vec<okpcb_contracts::wire::Diagnostic> = Vec::new();
    for placement in &snapshot.board.placements {
        placed.insert(placement.part_id.clone());
        let Some(part) = find_part(snapshot, &placement.part_id) else {
            continue;
        };
        let Ok(footprint) = resolve_part_footprint(part, assets) else {
            continue;
        };
        let Ok(resolved) = resolve_footprint(&footprint, &placement.part_id, placement, &stackup)
        else {
            continue;
        };
        if !outline_bounds.is_empty() {
            let rb = resolved.render_bounds;
            let inside = rb.min_x >= outline_bounds.min_x
                && rb.min_y >= outline_bounds.min_y
                && rb.max_x <= outline_bounds.max_x
                && rb.max_y <= outline_bounds.max_y;
            if !inside {
                errors.push(build_diagnostic(
                    "PLACEMENT_OUTSIDE_OUTLINE",
                    std::slice::from_ref(&placement.part_id),
                    &[],
                    format!("part `{}` leaves the board outline", placement.part_id),
                ));
            }
        }
    }

    if !snapshot.board.outline.contours.is_empty() {
        for part in &snapshot.circuit.parts {
            if !placed.contains(&part.id) {
                errors.push(build_diagnostic(
                    "PLACEMENT_PART_UNPLACED",
                    std::slice::from_ref(&part.id),
                    &[],
                    format!("part `{}` has no board placement", part.id),
                ));
            }
        }
    }

    errors.sort_by(|a, b| a.id.cmp(&b.id));
    let status = if errors.is_empty() { "pass" } else { "fail" };
    CheckSection {
        status: status.to_string(),
        errors,
        warnings: Vec::new(),
    }
}
