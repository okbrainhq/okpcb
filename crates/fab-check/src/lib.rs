//! `okpcb-fab-check` — independent manufacturing semantic checker.
//!
//! Parses emitted Gerber/Excellon/CSV/ZIP bytes back into a normalized model,
//! rebuilds conductive connectivity and manufacturing expectations from the raw
//! project/assets, and asserts §7.3 semantics. This crate depends only on
//! `okpcb-contracts`; it never imports `okpcb-fab` or `okpcb-core`.

pub mod connectivity;
pub mod csv;
pub mod error;
pub mod excellon;
pub mod expected;
pub mod geometry;
pub mod gerber;
pub mod limits;
pub mod model;
pub mod report;
pub mod rules;
pub mod source;
pub mod transform;

use okpcb_contracts::wire::ProjectSnapshot;
use serde_json::Value;

use crate::error::CheckError;
use crate::model::{CamLayer, ParsedFabSet};
use crate::report::{ArtifactRecord, FabSemanticReportV1};

fn is_drill(name: &str) -> bool {
    name.ends_with("-PTH.drl") || name.ends_with("-NPTH.drl")
}

fn is_copper_layer(layer: &CamLayer) -> bool {
    layer.function.starts_with("Copper,")
}

/// Parse and semantically validate the complete manufacturing set.
pub fn check_fab_set(
    snapshot: &ProjectSnapshot,
    assets: &[Value],
    gerber_zip: &[u8],
    bom_csv: &[u8],
    cpl_csv: &[u8],
) -> Result<FabSemanticReportV1, CheckError> {
    let members = source::parse_zip(gerber_zip)?;

    let mut report = FabSemanticReportV1::new(
        snapshot.id.clone(),
        snapshot.revision,
        snapshot.fab.profile.clone(),
    );

    let mut parsed = ParsedFabSet {
        member_names: members.iter().map(|(n, _)| n.clone()).collect(),
        ..ParsedFabSet::default()
    };

    // Parse members: Gerber layers + Excellon drills.
    for (name, bytes) in &members {
        report.artifacts.push(ArtifactRecord {
            name: name.clone(),
            byte_len: bytes.len(),
            sha256: okpcb_contracts::asset_digest::sha256_hex(bytes),
        });
        if is_drill(name) {
            let expected_type = if name.ends_with("-PTH.drl") {
                Some("PTH")
            } else {
                Some("NPTH")
            };
            let drills = excellon::parse_member(bytes, expected_type)?;
            parsed.drills.extend(drills);
        } else {
            let layer = gerber::parse_member(name, bytes)?;
            parsed.layers.push(layer);
        }
    }

    // Parse BOM and CPL.
    parsed.bom = csv::bom::parse_bom(bom_csv)?;
    parsed.cpl = csv::cpl::parse_cpl(cpl_csv)?;

    // Build expected model and reconstruct profile + connectivity.
    let expected = expected::build_expected(snapshot, assets)?;
    parsed.profile = rules::reconstruct_profile(&parsed.layers);

    let copper: Vec<CamLayer> = parsed
        .layers
        .iter()
        .filter(|l| is_copper_layer(l))
        .cloned()
        .collect();
    let conn = connectivity::compute_connectivity(&copper, &parsed.drills, &expected);

    // Run semantic checks.
    let diags = rules::run_all(&parsed, &expected, &conn);
    let mut diags = diags;
    if let Some(rules) = &snapshot.board.rules {
        diags.extend(rules::check_rules(&parsed, rules.copper.min_track_width_um));
    }
    for d in diags {
        if d.code == "FAB_MISSING_LCSC" {
            report.warnings.push(d);
        } else {
            report.errors.push(d);
        }
    }

    report.finalize();
    Ok(report)
}
