//! Phase 6 conformance runner.

use crate::HarnessError;
use crate::compare::compare;
use crate::phase6::discover::Phase6FixtureSet;
use crate::phase6::target::execute;
use crate::report::{FixtureResult, Report, Status};

/// Execute every fixture and compare exactly.
pub fn run(set: &Phase6FixtureSet) -> Result<Report, HarnessError> {
    let mut report = Report::new("run", Some("phase6"));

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
            required_by_build_item: 6,
            catalogued_only: false,
        });
    }

    Ok(report)
}

fn run_one(f: &crate::phase6::discover::Phase6Fixture) -> Result<(), String> {
    let actual = execute(&f.case).map_err(|e| e.to_string())?;
    let expected = f
        .case
        .expect
        .as_ref()
        .ok_or_else(|| "missing `expect`".to_string())?;
    compare(&actual, expected)
}
