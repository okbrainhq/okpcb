//! Route summary: status, unrouted nets, disconnected components, airwires,
//! via count, and total trace length.

use serde_json::Value;

use okpcb_contracts::wire::{Diagnostic, ProjectSnapshot, RouteSection};

use crate::analysis::model::BoardModel;
use crate::assets::catalog::AssetCatalog;
use crate::checks::diagnostic::build_diagnostic_at;
use crate::connectivity::{compute_connectivity, connectivity_response, dangling_components};
use crate::routing::ratsnest::compute_ratsnest;

/// Compute the route summary section.
pub fn compute_route(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
    model: &BoardModel,
) -> RouteSection {
    let result = compute_connectivity(snapshot, model);

    let mut errors: Vec<Diagnostic> = Vec::new();
    let mut warnings: Vec<Diagnostic> = Vec::new();

    // Shorts → route errors.
    for short in &result.shorts {
        errors.push(build_diagnostic_at(
            "CONNECTIVITY_SHORT",
            &short.objects,
            &[],
            None,
            format!(
                "component `{}` shorts nets {}",
                short.component_id,
                short.net_ids.join(", ")
            ),
        ));
    }

    // Dangling copper → route warnings.
    for dangling in dangling_components(snapshot, model) {
        warnings.push(build_diagnostic_at(
            "ROUTE_DANGLING_COPPER",
            &dangling,
            &[],
            None,
            "same-net copper has no required pad".to_string(),
        ));
    }

    // Per-net completeness.
    let mut unrouted: Vec<String> = Vec::new();
    let mut disconnected: serde_json::Map<String, Value> = serde_json::Map::new();
    for net in &snapshot.circuit.nets {
        if let Some(resp) = connectivity_response(snapshot, assets, model, &net.id) {
            if !resp.complete {
                unrouted.push(net.id.clone());
            }
            // Component count (relevant physical components) + unresolved
            // endpoints.
            let component_count = resp.components.len() + resp.remaining_endpoints.len();
            if component_count >= 2 {
                disconnected.insert(net.id.clone(), Value::from(component_count as i64));
            }
        } else {
            unrouted.push(net.id.clone());
        }
    }
    unrouted.sort();
    unrouted.dedup();

    let airwires = compute_ratsnest(snapshot, assets, model).len() as i64;
    let via_count = model.vias.len() as i64;
    let total_trace_um: i64 = model.traces.iter().map(|t| t.length_um).sum();

    let status = if !errors.is_empty() {
        "fail"
    } else if unrouted.is_empty() {
        "complete"
    } else {
        "incomplete"
    };

    RouteSection {
        status: status.to_string(),
        errors,
        warnings,
        unrouted_nets: unrouted,
        disconnected_components: disconnected,
        airwires,
        via_count,
        total_trace_um,
    }
}
