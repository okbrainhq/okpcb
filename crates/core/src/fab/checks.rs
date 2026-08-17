//! Source-state fabrication diagnostics (plan §4.3).
//!
//! These are the cheap, exporter-independent readiness checks computed before
//! any byte generation. The API layer merges the (expensive) emission and
//! parse-back diagnostics on top of this result.

use std::collections::BTreeMap;

use okpcb_contracts::wire::{Diagnostic, ProjectSnapshot};

use crate::assets::catalog::AssetCatalog;
use crate::board::outline::normalize_outline;
use crate::checks::diagnostic::build_diagnostic;
use crate::circuit::index::find_part;

/// The sorted `missing_lcsc` reference list.
pub fn missing_lcsc(snapshot: &ProjectSnapshot) -> Vec<String> {
    let mut out: Vec<String> = snapshot
        .fab
        .parts
        .iter()
        .filter(|p| !p.dnp && p.lcsc_part.is_none())
        .filter_map(|p| find_part(snapshot, &p.part_id).map(|part| part.reference.clone()))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The sorted `dnp_parts` reference list.
pub fn dnp_parts(snapshot: &ProjectSnapshot) -> Vec<String> {
    let mut out: Vec<String> = snapshot
        .fab
        .parts
        .iter()
        .filter(|p| p.dnp)
        .filter_map(|p| find_part(snapshot, &p.part_id).map(|part| part.reference.clone()))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// A case-folded key for designator-collision detection (ASCII only, matching
/// the JLCPCB normalizer's case-insensitive designator handling).
fn case_fold(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).collect()
}

/// The complete source-state fab diagnostics.
#[derive(Debug, Clone, Default)]
pub struct FabSource {
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
    pub missing_lcsc: Vec<String>,
    pub dnp_parts: Vec<String>,
}

impl FabSource {
    pub fn status(&self) -> &'static str {
        if !self.errors.is_empty() {
            "fail"
        } else if !self.warnings.is_empty() {
            "warn"
        } else {
            "pass"
        }
    }
}

/// Evaluate the exporter-independent source-state fab diagnostics.
pub fn evaluate_fab_source(snapshot: &ProjectSnapshot, _assets: &AssetCatalog) -> FabSource {
    let mut source = FabSource {
        missing_lcsc: missing_lcsc(snapshot),
        dnp_parts: dnp_parts(snapshot),
        ..FabSource::default()
    };

    // FAB_MISSING_LCSC (warning) for each blank non-DNP row.
    for fab in &snapshot.fab.parts {
        if fab.dnp || fab.lcsc_part.is_some() {
            continue;
        }
        source.warnings.push(build_diagnostic(
            "FAB_MISSING_LCSC",
            std::slice::from_ref(&fab.part_id),
            &[],
            format!("part `{}` has no LCSC part number", fab.part_id),
        ));
    }

    // FAB_PART_UNPLACED: a non-DNP part must have a placement to appear in CPL.
    let placed: std::collections::BTreeSet<String> = snapshot
        .board
        .placements
        .iter()
        .map(|p| p.part_id.clone())
        .collect();
    for fab in &snapshot.fab.parts {
        if fab.dnp || placed.contains(&fab.part_id) {
            continue;
        }
        source.errors.push(build_diagnostic(
            "FAB_PART_UNPLACED",
            std::slice::from_ref(&fab.part_id),
            &[],
            format!("part `{}` is not placed", fab.part_id),
        ));
    }

    // FAB_REFERENCE_CASE_COLLISION: two designators collide under ASCII case fold.
    let mut by_fold: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for part in &snapshot.circuit.parts {
        by_fold
            .entry(case_fold(&part.reference))
            .or_default()
            .push(part.id.clone());
    }
    for (fold, ids) in &by_fold {
        if ids.len() < 2 {
            continue;
        }
        let mut sorted = ids.clone();
        sorted.sort();
        source.errors.push(build_diagnostic(
            "FAB_REFERENCE_CASE_COLLISION",
            &sorted,
            &[],
            format!("designators collide under ASCII case fold (`{fold}`)"),
        ));
    }

    // FAB_MISSING_RULES: manufacturing rules are required for semantic export.
    if snapshot.board.rules.is_none() {
        source.errors.push(build_diagnostic(
            "FAB_MISSING_RULES",
            std::slice::from_ref(&snapshot.id),
            &[],
            "no manufacturing rules are declared".to_string(),
        ));
    }

    // FAB_PROFILE_INVALID: no single closed outer profile.
    if snapshot.board.outline.contours.is_empty() {
        source.errors.push(build_diagnostic(
            "FAB_PROFILE_INVALID",
            std::slice::from_ref(&snapshot.id),
            &[],
            "board has no outline".to_string(),
        ));
    } else if normalize_outline(&snapshot.board.outline).is_err() {
        source.errors.push(build_diagnostic(
            "FAB_PROFILE_INVALID",
            std::slice::from_ref(&snapshot.id),
            &[],
            "board outline is not a single closed outer profile".to_string(),
        ));
    }

    source.errors.sort_by(|a, b| a.id.cmp(&b.id));
    source.warnings.sort_by(|a, b| a.id.cmp(&b.id));
    source
}

#[cfg(test)]
mod tests {
    use super::*;
    use okpcb_contracts::wire::AssetRef;

    fn part(id: &str, reference: &str) -> okpcb_contracts::wire::CircuitPart {
        okpcb_contracts::wire::CircuitPart {
            id: id.to_string(),
            reference: reference.to_string(),
            value: "10k".to_string(),
            part_type: AssetRef {
                id: "pt".to_string(),
                version: 1,
                digest: "d".to_string(),
            },
            package_variant_id: "pkg".to_string(),
        }
    }

    #[test]
    fn missing_lcsc_and_dnp_are_sorted_and_exclusive() {
        let mut p = crate::empty_project::new("proj_1", "P");
        p.circuit.parts.push(part("a", "R1"));
        p.circuit.parts.push(part("b", "R2"));
        p.circuit.parts.push(part("c", "R3"));
        p.fab.parts.push(okpcb_contracts::wire::FabPart {
            part_id: "a".into(),
            lcsc_part: None,
            dnp: false,
            rotation_offset_mdeg: 0,
        });
        p.fab.parts.push(okpcb_contracts::wire::FabPart {
            part_id: "b".into(),
            lcsc_part: Some("C12345".into()),
            dnp: false,
            rotation_offset_mdeg: 0,
        });
        p.fab.parts.push(okpcb_contracts::wire::FabPart {
            part_id: "c".into(),
            lcsc_part: None,
            dnp: true,
            rotation_offset_mdeg: 0,
        });

        assert_eq!(missing_lcsc(&p), vec!["R1"]);
        assert_eq!(dnp_parts(&p), vec!["R3"]);
    }
}
