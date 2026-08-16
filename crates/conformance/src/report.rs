//! Machine-readable conformance report.

use serde::Serialize;

/// Status of a single fixture under the harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Passed,
    Failed,
    Skipped,
}

/// A per-fixture result.
#[derive(Debug, Clone, Serialize)]
pub struct FixtureResult {
    pub id: String,
    pub capability: String,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    pub required_by_build_item: i64,
    pub catalogued_only: bool,
}

/// Aggregate totals.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Totals {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
}

/// The full report.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub tool: String,
    pub mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    pub totals: Totals,
    pub results: Vec<FixtureResult>,
}

impl Report {
    pub fn new(mode: &str, target: Option<&str>) -> Self {
        Self {
            tool: "okpcb-conformance".to_string(),
            mode: mode.to_string(),
            target: target.map(str::to_string),
            totals: Totals::default(),
            results: Vec::new(),
        }
    }

    pub fn push(&mut self, result: FixtureResult) {
        self.totals.total += 1;
        match result.status {
            Status::Passed => self.totals.passed += 1,
            Status::Failed => self.totals.failed += 1,
            Status::Skipped => self.totals.skipped += 1,
        }
        self.results.push(result);
    }

    /// True when there are no failures.
    pub fn is_green(&self) -> bool {
        self.totals.failed == 0
    }
}
