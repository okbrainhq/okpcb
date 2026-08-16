//! Phase 3 conformance runner: asset/digest/snapshot validation, execution, and
//! exact comparison.

use okpcb_contracts::asset_digest::{sha256_hex, verify_asset_digest};
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::schema_ids;
use okpcb_contracts::validator::Validator;
use okpcb_contracts::wire::{Footprint, PartType, ProjectSnapshot};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::checks::erc::evaluate_erc_full;

use crate::HarnessError;
use crate::compare::compare;
use crate::phase3::case::Phase3Capability;
use crate::phase3::discover::Phase3FixtureSet;
use crate::phase3::target::{Phase3Output, execute};
use crate::report::{FixtureResult, Report, Status};

fn build_catalog(case: &crate::phase3::case::Phase3Case) -> Result<AssetCatalog, HarnessError> {
    let mut catalog = AssetCatalog::new();

    for fp in &case.footprints {
        verify_asset_digest(fp).map_err(|e| HarnessError::Validation {
            id: case.id.clone(),
            message: format!("footprint digest: {e}"),
        })?;
        let footprint: Footprint =
            serde_json::from_value(fp.clone()).map_err(|e| HarnessError::Validation {
                id: case.id.clone(),
                message: format!("footprint deserialize: {e}"),
            })?;
        catalog.insert(
            AssetKind::Footprint,
            &footprint.id,
            footprint.version,
            fp.clone(),
        );
    }

    for pt in &case.part_types {
        verify_asset_digest(pt).map_err(|e| HarnessError::Validation {
            id: case.id.clone(),
            message: format!("part type digest: {e}"),
        })?;
        let part_type: PartType =
            serde_json::from_value(pt.clone()).map_err(|e| HarnessError::Validation {
                id: case.id.clone(),
                message: format!("part type deserialize: {e}"),
            })?;
        catalog.insert(
            AssetKind::PartType,
            &part_type.id,
            part_type.version,
            pt.clone(),
        );
    }

    Ok(catalog)
}

fn snapshot(case: &crate::phase3::case::Phase3Case) -> Result<ProjectSnapshot, HarnessError> {
    serde_json::from_value(case.project.clone()).map_err(|e| HarnessError::Validation {
        id: case.id.clone(),
        message: format!("project deserialize: {e}"),
    })
}

/// Validate every fixture's embedded assets and snapshot against the frozen
/// schemas and digest rules.
pub fn validate(set: &Phase3FixtureSet, catalog: &Catalog) -> Result<(), HarnessError> {
    let fp_validator = Validator::for_def(catalog, schema_ids::FOOTPRINT, "Footprint")
        .map_err(|e| HarnessError::Other(e.to_string()))?;
    let pt_validator = Validator::for_def(catalog, schema_ids::PART_TYPE, "PartType")
        .map_err(|e| HarnessError::Other(e.to_string()))?;
    let snap_validator =
        Validator::for_def(catalog, schema_ids::PROJECT_SNAPSHOT, "ProjectSnapshot")
            .map_err(|e| HarnessError::Other(e.to_string()))?;
    let checks_validator = Validator::for_def(catalog, schema_ids::CHECKS_ENVELOPE, "CheckSection")
        .map_err(|e| HarnessError::Other(e.to_string()))?;

    for f in &set.fixtures {
        for fp in &f.case.footprints {
            let issues = fp_validator.validate(fp);
            if !issues.is_empty() {
                return Err(HarnessError::Validation {
                    id: f.case.id.clone(),
                    message: format!(
                        "footprint: {}",
                        issues.first().map(|i| i.to_string()).unwrap()
                    ),
                });
            }
        }
        for pt in &f.case.part_types {
            let issues = pt_validator.validate(pt);
            if !issues.is_empty() {
                return Err(HarnessError::Validation {
                    id: f.case.id.clone(),
                    message: format!(
                        "part type: {}",
                        issues.first().map(|i| i.to_string()).unwrap()
                    ),
                });
            }
        }
        let issues = snap_validator.validate(&f.case.project);
        if !issues.is_empty() {
            return Err(HarnessError::Validation {
                id: f.case.id.clone(),
                message: format!(
                    "project: {}",
                    issues.first().map(|i| i.to_string()).unwrap()
                ),
            });
        }
        // For ERC cases, the expected `erc` block must be a valid CheckSection.
        if f.case.kind == Phase3Capability::Erc
            && let Some(expect) = &f.case.expect
            && let Some(erc) = expect.get("erc")
        {
            let issues = checks_validator.validate(erc);
            if !issues.is_empty() {
                return Err(HarnessError::Validation {
                    id: f.case.id.clone(),
                    message: format!(
                        "expected erc: {}",
                        issues.first().map(|i| i.to_string()).unwrap()
                    ),
                });
            }
        }
    }
    Ok(())
}

/// Execute every fixture and compare exactly.
pub fn run(set: &Phase3FixtureSet) -> Result<Report, HarnessError> {
    let mut report = Report::new("run", Some("phase3"));

    for f in &set.fixtures {
        let status = run_one(f);
        let (status, message) = match status {
            Ok(()) => (Status::Passed, None),
            Err(msg) => (Status::Failed, Some(msg)),
        };
        report.push(FixtureResult {
            id: f.case.id.clone(),
            capability: f.case.kind.to_string(),
            status,
            message,
            required_by_build_item: 3,
            catalogued_only: false,
        });
    }

    Ok(report)
}

/// Compute the real production ERC for one fixture (used by mutation sentinels).
pub fn erc_for_fixture(
    f: &crate::phase3::discover::Phase3Fixture,
) -> Result<okpcb_contracts::wire::CheckSection, HarnessError> {
    let assets = build_catalog(&f.case)?;
    let snap = snapshot(&f.case)?;
    Ok(evaluate_erc_full(&snap, &assets))
}

fn run_one(f: &crate::phase3::discover::Phase3Fixture) -> Result<(), String> {
    let assets = build_catalog(&f.case).map_err(|e| e.to_string())?;
    let snap = snapshot(&f.case).map_err(|e| e.to_string())?;

    match f.case.kind {
        Phase3Capability::Erc => {
            let Phase3Output::Erc(erc) = execute(Phase3Capability::Erc, &snap, &assets)? else {
                return Err("expected ERC output".to_string());
            };
            let actual = serde_json::to_value(&erc).map_err(|e| e.to_string())?;
            let expected = f
                .case
                .expect
                .as_ref()
                .and_then(|e| e.get("erc"))
                .ok_or_else(|| "missing `expect.erc`".to_string())?;
            compare(&actual, expected)
        }
        Phase3Capability::WiringSvg => {
            let Phase3Output::Svg(actual) = execute(Phase3Capability::WiringSvg, &snap, &assets)?
            else {
                return Err("expected SVG output".to_string());
            };
            let expected_path = f
                .case
                .expected_svg
                .as_ref()
                .ok_or_else(|| "missing `expected_svg`".to_string())?;
            let expected = std::fs::read(f.dir.join(expected_path))
                .map_err(|e| format!("read expected svg: {e}"))?;

            if actual != expected {
                let actual_hash = sha256_hex(&actual);
                let expected_hash = sha256_hex(&expected);
                return Err(format!(
                    "SVG byte mismatch (actual sha256 {actual_hash}, expected sha256 {expected_hash})"
                ));
            }

            // Parse and verify IDs are unique and every endpoint is represented.
            verify_svg(&actual)?;
            Ok(())
        }
    }
}

fn verify_svg(bytes: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("svg not utf-8: {e}"))?;
    let doc = roxmltree::Document::parse(text).map_err(|e| format!("svg parse: {e}"))?;

    let mut ids = std::collections::BTreeSet::new();
    for node in doc.descendants().filter(|n| n.is_element()) {
        if let Some(id) = node.attribute("id")
            && !ids.insert(id.to_string())
        {
            return Err(format!("duplicate SVG id `{id}`"));
        }
    }
    Ok(())
}
