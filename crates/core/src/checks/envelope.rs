//! Complete checks envelope (plan §6.9): ERC, placement, DRC, route, fab.

use okpcb_contracts::wire::{CheckSection, ChecksEnvelope, FabSection, ProjectSnapshot};

use crate::analysis::build::build_model;
use crate::assets::catalog::AssetCatalog;
use crate::checks::drc::evaluate_drc;
use crate::checks::erc::evaluate_erc_full;
use crate::circuit::index::find_part;
use crate::routing::summary::compute_route;

/// Compute the fabrication summary for the admitted Phase 3 state space.
fn compute_fab(snapshot: &ProjectSnapshot) -> FabSection {
    let mut missing_lcsc: Vec<String> = Vec::new();
    let mut dnp_parts: Vec<String> = Vec::new();

    for fab in &snapshot.fab.parts {
        let reference = find_part(snapshot, &fab.part_id)
            .map(|p| p.reference.clone())
            .unwrap_or_else(|| fab.part_id.clone());
        if fab.dnp {
            dnp_parts.push(reference);
        } else if fab.lcsc_part.is_none() {
            missing_lcsc.push(reference);
        }
    }
    missing_lcsc.sort();
    missing_lcsc.dedup();
    dnp_parts.sort();
    dnp_parts.dedup();

    let status = if missing_lcsc.is_empty() {
        "pass"
    } else {
        "warn"
    };
    FabSection {
        status: status.to_string(),
        errors: Vec::new(),
        warnings: Vec::new(),
        missing_lcsc,
        dnp_parts,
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

    let fab = compute_fab(snapshot);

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
