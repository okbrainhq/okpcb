//! Shared test support for the conformance crate integration tests.

use std::path::PathBuf;

pub mod mutants;

/// Absolute path to `fixtures/v1`.
pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/v1")
}
