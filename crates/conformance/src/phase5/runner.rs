//! Phase 5 conformance runner.

use crate::HarnessError;
use crate::compare::compare;
use crate::phase5::discover::Phase5FixtureSet;
use crate::phase5::target::execute;
use crate::report::{FixtureResult, Report, Status};

/// Execute every fixture and compare exactly.
pub fn run(set: &Phase5FixtureSet) -> Result<Report, HarnessError> {
    let mut report = Report::new("run", Some("phase5"));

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
            required_by_build_item: 5,
            catalogued_only: false,
        });
    }

    Ok(report)
}

fn run_one(f: &crate::phase5::discover::Phase5Fixture) -> Result<(), String> {
    let actual = execute(&f.case).map_err(|e| e.to_string())?;
    let expected = f
        .case
        .expect
        .as_ref()
        .ok_or_else(|| "missing `expect`".to_string())?;
    compare(&actual, expected)
}
