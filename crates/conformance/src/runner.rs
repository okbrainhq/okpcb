//! Harness runner: validation and execution against a target.

use std::collections::HashSet;

use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::validator::Validator;
use serde_json::Value;

use crate::HarnessError;
use crate::case::Outcome;
use crate::compare::compare;
use crate::discover::FixtureSet;
use crate::report::{FixtureResult, Report, Status};
use crate::target::{Capability, ConformanceTarget, TargetError};

/// Canonical `$id` of the conformance fixture schema.
pub const CONFORMANCE_FIXTURE_SCHEMA_ID: &str =
    "https://okpcb.dev/spec/v1/schemas/conformance-fixture.schema.json";

fn def_name(capability: Capability, suffix: &str) -> String {
    format!("{}_{suffix}", capability.as_str())
}

fn validate_def(
    catalog: &Catalog,
    def_name: &str,
    instance: &Value,
) -> Result<Vec<String>, HarnessError> {
    let validator = Validator::for_def(catalog, CONFORMANCE_FIXTURE_SCHEMA_ID, def_name)
        .map_err(|e| HarnessError::Other(e.to_string()))?;
    Ok(validator
        .validate(instance)
        .into_iter()
        .map(|i| format!("{}: {}", i.pointer, i.message))
        .collect())
}

/// Validate every fixture input and expected result against its capability
/// schema, entirely offline.
pub fn validate(set: &FixtureSet, catalog: &Catalog) -> Result<(), HarnessError> {
    for fixture in &set.fixtures {
        let cap = fixture.capability();

        // 1. The whole document validates against the envelope schema.
        let envelope_validator =
            Validator::for_def(catalog, CONFORMANCE_FIXTURE_SCHEMA_ID, "FixtureEnvelope")
                .map_err(|e| HarnessError::Other(e.to_string()))?;
        let doc_issues = envelope_validator.validate(&fixture.raw);
        if !doc_issues.is_empty() {
            return Err(HarnessError::Validation {
                id: fixture.id().to_string(),
                message: doc_issues
                    .iter()
                    .map(|i| i.to_string())
                    .collect::<Vec<_>>()
                    .join("; "),
            });
        }

        // 2. Input validates against the capability input schema.
        let input_issues = validate_def(catalog, &def_name(cap, "input"), &fixture.case.input)?;
        if !input_issues.is_empty() {
            return Err(HarnessError::Validation {
                id: fixture.id().to_string(),
                message: format!("input: {}", input_issues.join("; ")),
            });
        }

        // 3. Expected result validates against its result schema.
        match fixture.case.expect.outcome {
            Outcome::Ok => {
                let value =
                    fixture
                        .case
                        .expect
                        .value
                        .as_ref()
                        .ok_or_else(|| HarnessError::Validation {
                            id: fixture.id().to_string(),
                            message: "positive fixture has no `expect.value`".to_string(),
                        })?;
                let issues = validate_def(catalog, &fixture.entry.result_schema, value)?;
                if !issues.is_empty() {
                    return Err(HarnessError::Validation {
                        id: fixture.id().to_string(),
                        message: format!("expected value: {}", issues.join("; ")),
                    });
                }
            }
            Outcome::Error => {
                let error =
                    fixture
                        .case
                        .expect
                        .error
                        .as_ref()
                        .ok_or_else(|| HarnessError::Validation {
                            id: fixture.id().to_string(),
                            message: "rejection fixture has no `expect.error`".to_string(),
                        })?;
                let error_value =
                    serde_json::to_value(error).map_err(|e| HarnessError::json(fixture.id(), e))?;
                let issues = validate_def(catalog, "rejection_error", &error_value)?;
                if !issues.is_empty() {
                    return Err(HarnessError::Validation {
                        id: fixture.id().to_string(),
                        message: format!("expected error: {}", issues.join("; ")),
                    });
                }
            }
        }
    }
    Ok(())
}

fn matches_error(actual: &TargetError, expected: &crate::case::ExpectError) -> bool {
    actual.stage == expected.stage && actual.code == expected.code && actual.path == expected.path
}

/// Execute every fixture against `target`, comparing results exactly.
///
/// Fixtures whose capability the target does not support are reported as
/// skipped (catalogued but not yet production-required) unless the capability
/// is in `required`, in which case the run fails.
pub fn run(
    set: &FixtureSet,
    target: &dyn ConformanceTarget,
    required: &HashSet<Capability>,
) -> Result<Report, HarnessError> {
    let supported: HashSet<Capability> = target.capabilities().iter().copied().collect();
    let mut report = Report::new("run", Some(target.name()));

    for fixture in &set.fixtures {
        let cap = fixture.capability();

        if !supported.contains(&cap) {
            if required.contains(&cap) {
                return Err(HarnessError::MissingCapability {
                    target: target.name().to_string(),
                    capability: cap.to_string(),
                });
            }
            report.push(FixtureResult {
                id: fixture.id().to_string(),
                capability: cap.to_string(),
                status: Status::Skipped,
                message: Some("capability catalogued but not production-required".to_string()),
                required_by_build_item: fixture.case.required_by_build_item,
                catalogued_only: true,
            });
            continue;
        }

        let result = target.execute(fixture.id(), cap, &fixture.case.input);
        let status = match (&result, &fixture.case.expect) {
            (Ok(actual), expect) if expect.outcome == Outcome::Ok => match expect.value.as_ref() {
                Some(expected) => match compare(actual, expected) {
                    Ok(()) => (Status::Passed, None),
                    Err(diff) => (Status::Failed, Some(diff)),
                },
                None => (
                    Status::Failed,
                    Some("positive fixture missing `expect.value`".into()),
                ),
            },
            (Err(err), expect) if expect.outcome == Outcome::Error => match expect.error.as_ref() {
                Some(expected) if matches_error(err, expected) => (Status::Passed, None),
                Some(expected) => (
                    Status::Failed,
                    Some(format!(
                        "error mismatch: got {{stage:{}, code:{}, path:{:?}}}, expected {{stage:{}, code:{}, path:{:?}}}",
                        err.stage, err.code, err.path, expected.stage, expected.code, expected.path
                    )),
                ),
                None => (
                    Status::Failed,
                    Some("rejection fixture missing `expect.error`".into()),
                ),
            },
            (Ok(_), _) => (
                Status::Failed,
                Some("target succeeded but fixture expected an error".into()),
            ),
            (Err(err), _) => (
                Status::Failed,
                Some(format!(
                    "target errored but fixture expected success: {}/{}",
                    err.stage, err.code
                )),
            ),
        };

        report.push(FixtureResult {
            id: fixture.id().to_string(),
            capability: cap.to_string(),
            status: status.0,
            message: status.1,
            required_by_build_item: fixture.case.required_by_build_item,
            catalogued_only: false,
        });
    }

    Ok(report)
}
