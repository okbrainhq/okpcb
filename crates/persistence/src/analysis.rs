//! Analysis bridge: compute DRC/connectivity/ratsnest from a snapshot and the
//! exact asset catalog, for strict-DRC admission and read models.

use std::collections::BTreeSet;

use okpcb_contracts::wire::{
    CheckSection, ChecksEnvelope, Diagnostic, DiagnosticDelta, ProjectSnapshot, RouteSection,
};
use okpcb_core::analysis::build::build_model;
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::checks::drc::evaluate_drc;

/// The sorted, deduplicated DRC error diagnostic IDs for a snapshot.
pub fn drc_error_ids(snapshot: &ProjectSnapshot, assets: &AssetCatalog) -> Vec<String> {
    let Ok(model) = build_model(snapshot, assets) else {
        return Vec::new();
    };
    let drc = evaluate_drc(snapshot, &model);
    let mut ids: Vec<String> = drc.errors.iter().map(|d| d.id.clone()).collect();
    ids.sort();
    ids.dedup();
    ids
}

fn section_diags(section: &CheckSection) -> impl Iterator<Item = &Diagnostic> {
    section.errors.iter().chain(section.warnings.iter())
}

fn route_diags(section: &RouteSection) -> impl Iterator<Item = &Diagnostic> {
    section.errors.iter().chain(section.warnings.iter())
}

fn all_diags(envelope: &ChecksEnvelope) -> Vec<&Diagnostic> {
    let mut out = Vec::new();
    out.extend(section_diags(&envelope.erc));
    out.extend(section_diags(&envelope.placement));
    out.extend(section_diags(&envelope.drc));
    out.extend(route_diags(&envelope.route));
    out.extend(
        envelope
            .fab
            .errors
            .iter()
            .chain(envelope.fab.warnings.iter()),
    );
    out
}

/// The full diagnostic delta between two checks envelopes, by diagnostic id.
pub fn checks_delta(pre: &ChecksEnvelope, post: &ChecksEnvelope) -> DiagnosticDelta {
    let pre_ids: BTreeSet<&str> = all_diags(pre).into_iter().map(|d| d.id.as_str()).collect();
    let post_ids: BTreeSet<&str> = all_diags(post).into_iter().map(|d| d.id.as_str()).collect();

    let mut added: Vec<Diagnostic> = all_diags(post)
        .into_iter()
        .filter(|d| !pre_ids.contains(d.id.as_str()))
        .cloned()
        .collect();
    added.sort_by(|a, b| a.id.cmp(&b.id));

    let mut removed: Vec<String> = all_diags(pre)
        .into_iter()
        .filter(|d| !post_ids.contains(d.id.as_str()))
        .map(|d| d.id.clone())
        .collect();
    removed.sort();
    removed.dedup();

    DiagnosticDelta { added, removed }
}
