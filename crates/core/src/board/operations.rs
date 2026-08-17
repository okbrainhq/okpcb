//! Board-domain operation logic (plan §7).
//!
//! Each function mutates a private snapshot clone and returns the affected
//! object ids, or an [`OpFailure`] that the reducer wraps with the operation
//! index. Failures always roll back the whole batch.

use okpcb_contracts::wire::{
    BoardOutline, CircuitPart, Footprint, PartType, Placement, PointUm, RuleSet, Stackup,
};

use crate::angle::normalize_angle_mdeg;
use crate::assets::binding::find_package_variant;
use crate::assets::catalog::AssetCatalog;
use crate::board::outline::normalize_outline;
use crate::board::stackup::validate_stackup;
use crate::circuit::index::find_part;
use crate::circuit::operations::OpFailure;
use crate::footprint::resolver::resolve_footprint;
use crate::layer::is_valid_stackup;
use crate::units::{MAX_COORDINATE_UM, MIN_COORDINATE_UM};

fn fail(path: &str, message: impl Into<String>) -> OpFailure {
    OpFailure {
        path: path.to_string(),
        message: message.into(),
    }
}

/// Resolve the exact footprint pinned by a circuit part.
pub fn resolve_part_footprint(
    part: &CircuitPart,
    assets: &AssetCatalog,
) -> Result<Footprint, OpFailure> {
    let part_type: PartType = assets.resolve_part_type(&part.part_type).ok_or_else(|| {
        fail(
            "/part_type",
            "part type does not resolve by id, version, and digest",
        )
    })?;
    let variant = find_package_variant(&part_type, &part.package_variant_id).ok_or_else(|| {
        fail(
            "/package_variant_id",
            "selected package variant does not exist",
        )
    })?;
    let footprint = assets
        .resolve_footprint(&variant.footprint)
        .ok_or_else(|| fail("/package_variant_id", "pinned footprint does not resolve"))?;
    Ok(footprint)
}

fn in_domain(b: crate::units::Bounds) -> bool {
    b.min_x >= MIN_COORDINATE_UM
        && b.min_y >= MIN_COORDINATE_UM
        && b.max_x <= MAX_COORDINATE_UM
        && b.max_y <= MAX_COORDINATE_UM
}

fn placement_index(
    snapshot: &okpcb_contracts::wire::ProjectSnapshot,
    part_id: &str,
) -> Option<usize> {
    snapshot
        .board
        .placements
        .iter()
        .position(|p| p.part_id == part_id)
}

fn resolve_placed_part(
    snapshot: &okpcb_contracts::wire::ProjectSnapshot,
    placement: &Placement,
    assets: &AssetCatalog,
) -> Result<(), OpFailure> {
    let part = find_part(snapshot, &placement.part_id).ok_or_else(|| {
        fail(
            "/part_id",
            format!("part `{}` does not exist", placement.part_id),
        )
    })?;
    let footprint = resolve_part_footprint(part, assets)?;
    let stackup = snapshot.board.stackup.layer_names();
    let resolved = resolve_footprint(&footprint, &placement.part_id, placement, &stackup)
        .map_err(|e| fail("/placement", e.message))?;
    if !in_domain(resolved.render_bounds) {
        return Err(fail(
            "/position",
            "placement resolves outside the coordinate domain",
        ));
    }
    Ok(())
}

/// Preconditions shared by `place_part` (board must be configured).
fn require_board_configured(
    snapshot: &okpcb_contracts::wire::ProjectSnapshot,
) -> Result<(), OpFailure> {
    if snapshot.board.outline.contours.is_empty() {
        return Err(fail("/outline", "board outline is empty"));
    }
    if snapshot.board.stackup.layers.is_empty()
        || !is_valid_stackup(&snapshot.board.stackup.layer_names())
    {
        return Err(fail("/stackup", "board stackup is not complete"));
    }
    if snapshot.board.rules.is_none() {
        return Err(fail("/rules", "board rules are not configured"));
    }
    Ok(())
}

pub fn set_outline(
    snapshot: &mut okpcb_contracts::wire::ProjectSnapshot,
    outline: &BoardOutline,
) -> Result<Vec<String>, OpFailure> {
    if outline.contours.is_empty() {
        if !snapshot.board.placements.is_empty()
            || !snapshot.board.copper.traces.is_empty()
            || !snapshot.board.copper.vias.is_empty()
            || !snapshot.board.copper.regions.is_empty()
            || !snapshot.board.copper.zone_intents.is_empty()
        {
            return Err(fail(
                "/outline",
                "an empty outline requires no placements and no copper",
            ));
        }
        snapshot.board.outline = BoardOutline {
            contours: Vec::new(),
        };
        return Ok(vec!["board:outline".to_string()]);
    }

    let normalized =
        normalize_outline(outline).map_err(|e| fail(&format!("/outline{}", e.path), e.message))?;
    snapshot.board.outline = normalized;
    Ok(vec!["board:outline".to_string()])
}

pub fn set_stackup(
    snapshot: &mut okpcb_contracts::wire::ProjectSnapshot,
    stackup: &Stackup,
    assets: &AssetCatalog,
) -> Result<Vec<String>, OpFailure> {
    if stackup.layers.is_empty() {
        if !snapshot.board.placements.is_empty()
            || !snapshot.board.copper.traces.is_empty()
            || !snapshot.board.copper.vias.is_empty()
            || !snapshot.board.copper.regions.is_empty()
        {
            return Err(fail(
                "/stackup",
                "an empty stackup requires no placements and no copper",
            ));
        }
        snapshot.board.stackup = Stackup::default();
        return Ok(vec!["board:stackup".to_string()]);
    }

    validate_stackup(stackup)?;

    // Copper must not reference a layer removed by the candidate stackup.
    let candidate_names = stackup.layer_names();
    for layer in crate::copper::copper_layers_in_use(snapshot) {
        if !candidate_names.contains(&layer) {
            return Err(fail(
                "/stackup",
                format!("layer `{layer}` is still used by copper"),
            ));
        }
    }

    // Every placed footprint must re-resolve under the candidate stackup.
    for placement in &snapshot.board.placements {
        let part = find_part(snapshot, &placement.part_id)
            .ok_or_else(|| fail("/part_id", "placed part does not exist"))?;
        let footprint = resolve_part_footprint(part, assets)?;
        resolve_footprint(&footprint, &placement.part_id, placement, &candidate_names)
            .map_err(|e| fail("/stackup", e.message))?;
    }

    snapshot.board.stackup = stackup.clone();
    Ok(vec!["board:stackup".to_string()])
}

pub fn set_rules(
    snapshot: &mut okpcb_contracts::wire::ProjectSnapshot,
    rules: &RuleSet,
) -> Result<Vec<String>, OpFailure> {
    snapshot.board.rules = Some(rules.clone());
    Ok(vec!["board:rules".to_string()])
}

pub fn place_part(
    snapshot: &mut okpcb_contracts::wire::ProjectSnapshot,
    part_id: &str,
    position: &PointUm,
    rotation_mdeg: i64,
    side: &str,
    assets: &AssetCatalog,
) -> Result<Vec<String>, OpFailure> {
    if find_part(snapshot, part_id).is_none() {
        return Err(fail("/part_id", format!("part `{part_id}` does not exist")));
    }
    if placement_index(snapshot, part_id).is_some() {
        return Err(fail(
            "/part_id",
            format!("part `{part_id}` is already placed"),
        ));
    }
    require_board_configured(snapshot)?;

    let rotation = normalize_angle_mdeg(rotation_mdeg);
    let placement = Placement {
        part_id: part_id.to_string(),
        position: *position,
        rotation_mdeg: rotation,
        side: side.to_string(),
    };
    resolve_placed_part(snapshot, &placement, assets)?;

    snapshot.board.placements.push(placement);
    snapshot
        .board
        .placements
        .sort_by(|a, b| a.part_id.cmp(&b.part_id));
    Ok(vec![part_id.to_string()])
}

pub fn move_part(
    snapshot: &mut okpcb_contracts::wire::ProjectSnapshot,
    part_id: &str,
    position: &PointUm,
    assets: &AssetCatalog,
) -> Result<Vec<String>, OpFailure> {
    let idx = placement_index(snapshot, part_id)
        .ok_or_else(|| fail("/part_id", format!("part `{part_id}` is not placed")))?;
    let mut candidate = snapshot.board.placements[idx].clone();
    candidate.position = *position;
    resolve_placed_part(snapshot, &candidate, assets)?;
    snapshot.board.placements[idx].position = *position;
    Ok(vec![part_id.to_string()])
}

pub fn rotate_part(
    snapshot: &mut okpcb_contracts::wire::ProjectSnapshot,
    part_id: &str,
    rotation_mdeg: i64,
    assets: &AssetCatalog,
) -> Result<Vec<String>, OpFailure> {
    let idx = placement_index(snapshot, part_id)
        .ok_or_else(|| fail("/part_id", format!("part `{part_id}` is not placed")))?;
    let mut candidate = snapshot.board.placements[idx].clone();
    candidate.rotation_mdeg = normalize_angle_mdeg(rotation_mdeg);
    resolve_placed_part(snapshot, &candidate, assets)?;
    snapshot.board.placements[idx].rotation_mdeg = normalize_angle_mdeg(rotation_mdeg);
    Ok(vec![part_id.to_string()])
}

pub fn flip_part(
    snapshot: &mut okpcb_contracts::wire::ProjectSnapshot,
    part_id: &str,
    side: &str,
    assets: &AssetCatalog,
) -> Result<Vec<String>, OpFailure> {
    let idx = placement_index(snapshot, part_id)
        .ok_or_else(|| fail("/part_id", format!("part `{part_id}` is not placed")))?;
    let mut candidate = snapshot.board.placements[idx].clone();
    candidate.side = side.to_string();
    resolve_placed_part(snapshot, &candidate, assets)?;
    snapshot.board.placements[idx].side = side.to_string();
    Ok(vec![part_id.to_string()])
}

pub fn unplace_part(
    snapshot: &mut okpcb_contracts::wire::ProjectSnapshot,
    part_id: &str,
) -> Result<Vec<String>, OpFailure> {
    let idx = placement_index(snapshot, part_id)
        .ok_or_else(|| fail("/part_id", format!("part `{part_id}` is not placed")))?;
    snapshot.board.placements.remove(idx);
    Ok(vec![part_id.to_string()])
}
