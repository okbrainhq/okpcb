//! Complete checks envelope (plan §6.9).

use okpcb_contracts::wire::{
    CheckSection, ChecksEnvelope, FabSection, ProjectSnapshot, RouteSection,
};
use serde_json::Value;

use crate::assets::catalog::AssetCatalog;
use crate::checks::erc::evaluate_erc_full;
use crate::circuit::index::find_part;

/// Compute the routing summary for the admitted Phase 3 state space.
fn compute_route(snapshot: &ProjectSnapshot) -> RouteSection {
    let nets = &snapshot.circuit.nets;
    let mut unrouted_nets: Vec<String> = nets.iter().map(|n| n.id.clone()).collect();
    unrouted_nets.sort();

    let mut disconnected_components = serde_json::Map::new();
    let mut airwires: i64 = 0;
    for net in nets {
        let count = net.pins.len() as i64;
        if count >= 2 {
            disconnected_components.insert(net.id.clone(), Value::from(count));
        }
        airwires += (count - 1).max(0);
    }

    let status = if nets.is_empty() {
        "complete"
    } else {
        "incomplete"
    };

    RouteSection {
        status: status.to_string(),
        errors: Vec::new(),
        warnings: Vec::new(),
        unrouted_nets,
        disconnected_components,
        airwires,
        via_count: 0,
        total_trace_um: 0,
    }
}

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
    let drc = CheckSection::pass();
    let route = compute_route(snapshot);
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
