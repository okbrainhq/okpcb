//! Phase 4 conformance runner.

use crate::HarnessError;
use crate::compare::compare;
use crate::phase4::case::Phase4Capability;
use crate::phase4::discover::Phase4FixtureSet;
use crate::phase4::target::{Phase4Output, execute};
use crate::report::{FixtureResult, Report, Status};

/// Execute every fixture and compare exactly.
pub fn run(set: &Phase4FixtureSet) -> Result<Report, HarnessError> {
    let mut report = Report::new("run", Some("phase4"));

    for f in &set.fixtures {
        let result = run_one(f);
        let (status, message) = match result {
            Ok(()) => (Status::Passed, None),
            Err(msg) => (Status::Failed, Some(msg)),
        };
        report.push(FixtureResult {
            id: f.case.id.clone(),
            capability: f.case.kind.to_string(),
            status,
            message,
            required_by_build_item: 4,
            catalogued_only: false,
        });
    }

    Ok(report)
}

fn run_one(f: &crate::phase4::discover::Phase4Fixture) -> Result<(), String> {
    let output = execute(&f.case).map_err(|e| e.to_string())?;
    match f.case.kind {
        Phase4Capability::BoardSvg => {
            let Phase4Output::Svg(actual) = output else {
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
                return Err("SVG byte mismatch".to_string());
            }
            verify_svg(&actual)?;
            Ok(())
        }
        _ => {
            let Phase4Output::Json(actual) = output else {
                return Err("expected JSON output".to_string());
            };
            let expected = f
                .case
                .expect
                .as_ref()
                .ok_or_else(|| "missing `expect`".to_string())?;
            compare(&actual, expected)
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
