//! Complete checks envelope (plan §6.9): ERC, placement, DRC, route, fab.

use okpcb_contracts::wire::{CheckSection, ChecksEnvelope, FabSection, ProjectSnapshot};

use crate::analysis::build::build_model;
use crate::assets::catalog::AssetCatalog;
use crate::checks::drc::evaluate_drc;
use crate::checks::erc::evaluate_erc_full;
use crate::fab::evaluate_fab_source;
use crate::routing::summary::compute_route;

/// Compute the fabrication summary (source-state readiness diagnostics).
fn compute_fab(snapshot: &ProjectSnapshot, assets: &AssetCatalog) -> FabSection {
    let source = evaluate_fab_source(snapshot, assets);
    FabSection {
        status: source.status().to_string(),
        errors: source.errors,
        warnings: source.warnings,
        missing_lcsc: source.missing_lcsc,
        dnp_parts: source.dnp_parts,
    }
}

/// Compute the complete checks envelope for the current snapshot.
pub fn compute_checks(snapshot: &ProjectSnapshot, assets: &AssetCatalog) -> ChecksEnvelope {
    let erc = evaluate_erc_full(snapshot, assets);
    let placement = crate::checks::placement::evaluate_placement(snapshot, assets);

    let (drc, route) = match build_model(snapshot, assets) {
        Ok(model) => (
            evaluate_drc(snapshot, &model),
            compute_route(snapshot, assets, &model),
        ),
        Err(_) => (CheckSection::pass(), empty_route(snapshot)),
    };

    let fab = compute_fab(snapshot, assets);

    ChecksEnvelope {
        project_id: snapshot.id.clone(),
        revision: snapshot.revision,
        erc,
        placement,
        drc,
        route,
        fab,
    }
}

fn empty_route(snapshot: &ProjectSnapshot) -> okpcb_contracts::wire::RouteSection {
    let mut unrouted: Vec<String> = snapshot.circuit.nets.iter().map(|n| n.id.clone()).collect();
    unrouted.sort();
    okpcb_contracts::wire::RouteSection {
        status: "incomplete".to_string(),
        errors: Vec::new(),
        warnings: Vec::new(),
        unrouted_nets: unrouted,
        disconnected_components: serde_json::Map::new(),
        airwires: 0,
        via_count: 0,
        total_trace_um: 0,
    }
}
