//! Phase 6 execution target.

use okpcb_contracts::asset_digest::verify_asset_digest;
use okpcb_contracts::wire::{Footprint, PartType, ProjectSnapshot};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_fab::build_export_input;
use okpcb_fab::csv::{emit_bom, emit_cpl};
use okpcb_fab::emit_all;
use okpcb_fab::excellon::emit_excellon_members;
use okpcb_fab::gerber::emit_gerber_members;
use okpcb_fab_check::check_fab_set;
use serde_json::{Value, json};

use crate::phase6::case::{Phase6Capability, Phase6Case};

fn build_catalog(case: &Phase6Case) -> Result<AssetCatalog, String> {
    let mut catalog = AssetCatalog::new();
    for fp in &case.footprints {
        verify_asset_digest(fp).map_err(|e| e.to_string())?;
        let footprint: Footprint = serde_json::from_value(fp.clone()).map_err(|e| e.to_string())?;
        catalog.insert(
            AssetKind::Footprint,
            &footprint.id,
            footprint.version,
            fp.clone(),
        );
    }
    for pt in &case.part_types {
        verify_asset_digest(pt).map_err(|e| e.to_string())?;
        let part_type: PartType = serde_json::from_value(pt.clone()).map_err(|e| e.to_string())?;
        catalog.insert(
            AssetKind::PartType,
            &part_type.id,
            part_type.version,
            pt.clone(),
        );
    }
    Ok(catalog)
}

fn build_snapshot(case: &Phase6Case, assets: &AssetCatalog) -> Result<ProjectSnapshot, String> {
    let base: ProjectSnapshot = case
        .project
        .as_ref()
        .map(|p| serde_json::from_value(p.clone()).map_err(|e| e.to_string()))
        .transpose()?
        .unwrap_or_else(|| okpcb_core::empty_project::new("proj_p6", "P6"));

    let mut snapshot = base;
    for env_value in &case.operations {
        let env: okpcb_contracts::wire::OperationEnvelope =
            serde_json::from_value(env_value.clone()).map_err(|e| e.to_string())?;
        let reduced = okpcb_core::reducer::reduce_batch(&snapshot, &env, assets)
            .map_err(|e| e.to_string())?;
        snapshot = reduced.snapshot;
    }
    Ok(snapshot)
}

fn raw_assets(case: &Phase6Case) -> Vec<Value> {
    case.footprints
        .iter()
        .chain(case.part_types.iter())
        .cloned()
        .collect()
}

/// Execute a Phase 6 capability against a case.
pub fn execute(case: &Phase6Case) -> Result<Value, String> {
    match case.kind {
        Phase6Capability::MalformedRejection => {
            let b64 = case.malformed.as_ref().ok_or("malformed")?;
            let bytes = base64_decode(b64)?;
            // The malformed bytes are a ZIP archive; parse_zip must reject it.
            let result = okpcb_fab_check::source::parse_zip(&bytes);
            Ok(json!({ "rejected": result.is_err() }))
        }
        Phase6Capability::JlcpcbTransform => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let input = build_export_input(&snapshot, &assets).map_err(|e| e.to_string())?;
            let origin = (input.origin.x_um, input.origin.y_um);
            let cpl = emit_cpl(&input).map_err(|e| e.to_string())?;
            let text = String::from_utf8(cpl).map_err(|e| e.to_string())?;
            let placements =
                okpcb_fab_check::csv::cpl::parse_cpl(text.as_bytes()).map_err(|e| e.to_string())?;
            Ok(json!({
                "origin": [origin.0, origin.1],
                "rotations": placements.iter().map(|p| p.rotation_mdeg).collect::<Vec<_>>(),
            }))
        }
        Phase6Capability::BomCsv => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let input = build_export_input(&snapshot, &assets).map_err(|e| e.to_string())?;
            let bom = emit_bom(&input).map_err(|e| e.to_string())?;
            let text = String::from_utf8(bom).map_err(|e| e.to_string())?;
            let groups =
                okpcb_fab_check::csv::bom::parse_bom(text.as_bytes()).map_err(|e| e.to_string())?;
            Ok(json!({
                "groups": groups.iter().map(|g| g.designators.join(", ")).collect::<Vec<_>>(),
                "count": groups.len(),
            }))
        }
        Phase6Capability::CplCsv => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let input = build_export_input(&snapshot, &assets).map_err(|e| e.to_string())?;
            let cpl = emit_cpl(&input).map_err(|e| e.to_string())?;
            let text = String::from_utf8(cpl).map_err(|e| e.to_string())?;
            let placements =
                okpcb_fab_check::csv::cpl::parse_cpl(text.as_bytes()).map_err(|e| e.to_string())?;
            Ok(json!({
                "designators": placements.iter().map(|p| p.designator.clone()).collect::<Vec<_>>(),
                "count": placements.len(),
            }))
        }
        Phase6Capability::GerberX2 => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let input = build_export_input(&snapshot, &assets).map_err(|e| e.to_string())?;
            let members = emit_gerber_members(&input).map_err(|e| e.to_string())?;
            let functions: Vec<String> = members
                .iter()
                .map(|(_, text)| {
                    text.lines()
                        .find(|l| l.contains("%TF.FileFunction,"))
                        .map(|l| l.to_string())
                        .unwrap_or_default()
                })
                .collect();
            Ok(json!({ "members": members.len(), "functions": functions }))
        }
        Phase6Capability::Excellon2 => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let input = build_export_input(&snapshot, &assets).map_err(|e| e.to_string())?;
            let members = emit_excellon_members(&input).map_err(|e| e.to_string())?;
            Ok(json!({ "members": members.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>() }))
        }
        Phase6Capability::FabParseBack
        | Phase6Capability::FabConnectivity
        | Phase6Capability::FabRules
        | Phase6Capability::FabDeterminism => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let input = build_export_input(&snapshot, &assets).map_err(|e| e.to_string())?;
            let raw = raw_assets(case);

            let bundle_a = emit_all(&input).map_err(|e| e.to_string())?;
            let report = check_fab_set(
                &snapshot,
                &raw,
                &bundle_a.gerber_zip,
                &bundle_a.bom,
                &bundle_a.cpl,
            )
            .map_err(|e| e.to_string())?;

            let codes: Vec<String> = report.errors.iter().map(|d| d.code.clone()).collect();

            let outcome = match case.kind {
                Phase6Capability::FabParseBack => {
                    json!({ "status": report.status, "errors": codes })
                }
                Phase6Capability::FabConnectivity => {
                    let open = codes.iter().any(|c| c == "FAB_CAM_OPEN");
                    let short = codes.iter().any(|c| c == "FAB_CAM_SHORT");
                    json!({ "open": open, "short": short })
                }
                Phase6Capability::FabRules => {
                    let width = codes.iter().any(|c| c == "FAB_CAM_WIDTH");
                    json!({ "width_violation": width })
                }
                Phase6Capability::FabDeterminism => {
                    let bundle_b = emit_all(&input).map_err(|e| e.to_string())?;
                    json!({
                        "bom_identical": bundle_a.bom == bundle_b.bom,
                        "cpl_identical": bundle_a.cpl == bundle_b.cpl,
                        "zip_identical": bundle_a.gerber_zip == bundle_b.gerber_zip,
                    })
                }
                _ => unreachable!(),
            };
            Ok(outcome)
        }
    }
}

fn base64_decode(s: &str) -> Result<Vec<u8>, String> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(s)
        .map_err(|e| e.to_string())
}
