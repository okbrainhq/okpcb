//! Shared test support for the conformance crate integration tests.

#![allow(dead_code)]

use std::path::PathBuf;

pub mod mutants;
pub mod phase3_mutants;

/// Absolute path to `fixtures/v1`.
pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/v1")
}

/// Absolute path to `fixtures/phase3`.
pub fn phase3_fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/phase3")
}
