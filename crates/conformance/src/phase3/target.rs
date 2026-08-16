//! Phase 3 execution target: ERC and wiring SVG.

use okpcb_contracts::wire::{CheckSection, ProjectSnapshot};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::checks::erc::evaluate_erc_full;
use okpcb_projections::wiring::render_wiring_svg;

use crate::phase3::case::Phase3Capability;

/// The output of executing one Phase 3 capability.
pub enum Phase3Output {
    Erc(CheckSection),
    Svg(Vec<u8>),
}

/// Execute a Phase 3 capability against a snapshot and exact asset catalog.
pub fn execute(
    capability: Phase3Capability,
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> Result<Phase3Output, String> {
    match capability {
        Phase3Capability::Erc => Ok(Phase3Output::Erc(evaluate_erc_full(snapshot, assets))),
        Phase3Capability::WiringSvg => {
            let bytes = render_wiring_svg(snapshot, assets).map_err(|e| e.to_string())?;
            Ok(Phase3Output::Svg(bytes))
        }
    }
}
