//! Board render model: sorted placements and resolved geometry.

use okpcb_contracts::wire::{BoardOutline, ProjectSnapshot};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::board::operations::resolve_part_footprint;
use okpcb_core::circuit::index::find_part;
use okpcb_core::footprint::resolved::ResolvedFootprint;
use okpcb_core::footprint::resolver::resolve_footprint;
use okpcb_core::units::Bounds;

/// A board render failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardRenderError {
    pub message: String,
}

impl std::fmt::Display for BoardRenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "board render failed: {}", self.message)
    }
}

/// The sorted, resolved board render model.
#[derive(Debug, Clone)]
pub struct BoardRenderModel {
    pub project_id: String,
    pub revision: u64,
    pub outline: BoardOutline,
    pub stackup: Vec<String>,
    pub placements: Vec<ResolvedFootprint>,
    pub outline_bounds: Bounds,
    pub render_bounds: Bounds,
}

/// Build the board render model from a snapshot and exact asset catalog.
pub fn build_model(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> Result<BoardRenderModel, BoardRenderError> {
    let stackup = snapshot.board.stackup.layer_names();

    let mut placements: Vec<(String, ResolvedFootprint)> = Vec::new();
    for placement in &snapshot.board.placements {
        let Some(part) = find_part(snapshot, &placement.part_id) else {
            continue;
        };
        let footprint = resolve_part_footprint(part, assets)
            .map_err(|e| BoardRenderError { message: e.message })?;
        let resolved = resolve_footprint(&footprint, &placement.part_id, placement, &stackup)
            .map_err(|e| BoardRenderError { message: e.message })?;
        placements.push((placement.part_id.clone(), resolved));
    }
    placements.sort_by(|a, b| a.0.cmp(&b.0));

    let outline_bounds = okpcb_core::board::outline::outline_bounds(&snapshot.board.outline);

    let mut render_bounds = outline_bounds;
    for (_, resolved) in &placements {
        render_bounds = render_bounds.union(&resolved.render_bounds);
    }

    Ok(BoardRenderModel {
        project_id: snapshot.id.clone(),
        revision: snapshot.revision,
        outline: snapshot.board.outline.clone(),
        stackup,
        placements: placements.into_iter().map(|(_, r)| r).collect(),
        outline_bounds,
        render_bounds,
    })
}
