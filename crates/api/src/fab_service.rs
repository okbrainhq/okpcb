//! Fabrication export/check orchestration (plan §14).
//!
//! Loads one coherent snapshot + asset catalog, emits all artifacts in memory,
//! parses every byte back through the independent checker, and returns artifacts
//! only when the semantic report has no errors.

use okpcb_contracts::wire::{Diagnostic, ProjectSnapshot};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::fab::evaluate_fab_source;
use okpcb_fab::FabBundle;
use okpcb_fab::build_export_input;
use okpcb_fab::emit_all;
use okpcb_fab_check::check_fab_set;
use okpcb_fab_check::report::FabSemanticReportV1;
use serde_json::Value;

/// The validated manufacturing artifacts.
pub struct FabArtifacts {
    pub bom: Vec<u8>,
    pub cpl: Vec<u8>,
    pub gerber_zip: Vec<u8>,
    pub report: FabSemanticReportV1,
}

/// Collect the raw immutable assets (footprints + part types) referenced by the
/// snapshot into a flat JSON list for the independent checker.
fn collect_assets(snapshot: &ProjectSnapshot, catalog: &AssetCatalog) -> Vec<Value> {
    let mut out = Vec::new();
    let mut seen: std::collections::BTreeSet<(String, u64)> = std::collections::BTreeSet::new();

    for part in &snapshot.circuit.parts {
        if let Some(v) = catalog.get(
            AssetKind::PartType,
            &part.part_type.id,
            part.part_type.version,
        ) {
            if seen.insert((part.part_type.id.clone(), part.part_type.version)) {
                out.push(v.clone());
            }
            // Resolve the footprint through the part type's selected variant.
            if let Ok(pt) = serde_json::from_value::<okpcb_contracts::wire::PartType>(v.clone())
                && let Some(variant) = pt
                    .package_variants
                    .iter()
                    .find(|v| v.id == part.package_variant_id)
            {
                let fp = &variant.footprint;
                if let Some(fv) = catalog.get(AssetKind::Footprint, &fp.id, fp.version)
                    && seen.insert((fp.id.clone(), fp.version))
                {
                    out.push(fv.clone());
                }
            }
        }
    }
    out
}

/// Build and validate the complete manufacturing set for one snapshot.
///
/// Returns the artifacts only when the independent report has no errors;
/// otherwise returns the collected fab diagnostics (source + checker).
pub fn build_and_check(
    snapshot: &ProjectSnapshot,
    catalog: &AssetCatalog,
) -> Result<FabArtifacts, Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();

    // Source readiness.
    let source = evaluate_fab_source(snapshot, catalog);
    diagnostics.extend(source.errors);

    // Build + emit.
    let input = match build_export_input(snapshot, catalog) {
        Ok(input) => input,
        Err(e) => {
            diagnostics.push(fab_diagnostic(e.code, e.message));
            return Err(diagnostics);
        }
    };
    let FabBundle {
        bom,
        cpl,
        gerber_zip,
        ..
    } = match emit_all(&input) {
        Ok(bundle) => bundle,
        Err(e) => {
            diagnostics.push(fab_diagnostic(e.code, e.message));
            return Err(diagnostics);
        }
    };

    // Independent parse-back.
    let assets = collect_assets(snapshot, catalog);
    let report = match check_fab_set(snapshot, &assets, &gerber_zip, &bom, &cpl) {
        Ok(report) => report,
        Err(e) => {
            diagnostics.push(fab_diagnostic(e.code, e.message));
            return Err(diagnostics);
        }
    };

    if report.has_errors() {
        diagnostics.extend(report.errors.clone());
        return Err(diagnostics);
    }

    Ok(FabArtifacts {
        bom,
        cpl,
        gerber_zip,
        report,
    })
}

fn fab_diagnostic(code: &str, message: String) -> Diagnostic {
    Diagnostic {
        id: format!("diag_fab_{code}"),
        code: code.to_string(),
        objects: Vec::new(),
        location: None,
        measurements: Vec::new(),
        message,
    }
}
