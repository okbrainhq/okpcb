//! Fixture case model.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::target::Capability;

/// The expected outcome of a fixture: success value or structured error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Ok,
    Error,
}

/// A structured error expectation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpectError {
    pub stage: String,
    pub code: String,
    #[serde(default)]
    pub path: Option<String>,
}

/// The `expect` block of a fixture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expectation {
    pub outcome: Outcome,
    #[serde(default)]
    pub value: Option<Value>,
    #[serde(default)]
    pub diagnostic_codes: Vec<String>,
    #[serde(default)]
    pub error: Option<ExpectError>,
}

/// A single parsed fixture document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Case {
    #[serde(rename = "$schema")]
    pub schema: Option<String>,
    pub fixture_version: i64,
    pub id: String,
    pub description: String,
    pub capability: Capability,
    pub required_by_build_item: i64,
    pub tags: Vec<String>,
    pub input: Value,
    pub expect: Expectation,
}

impl Case {
    /// True when the fixture expects a successful, value-bearing result.
    pub fn is_positive(&self) -> bool {
        self.expect.outcome == Outcome::Ok
    }
}
