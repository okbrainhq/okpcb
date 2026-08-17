//! Shared test support for the conformance crate integration tests.

#![allow(dead_code)]

use std::path::PathBuf;

pub mod mutants;
pub mod phase3_mutants;
pub mod phase4_mutants;
pub mod phase5_mutants;
pub mod phase6_mutants;

/// Absolute path to `fixtures/v1`.
pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/v1")
}

/// Absolute path to `fixtures/phase3`.
pub fn phase3_fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/phase3")
}

/// Absolute path to `fixtures/phase4`.
pub fn phase4_fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/phase4")
}

/// Absolute path to `fixtures/phase5`.
pub fn phase5_fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/phase5")
}

/// Absolute path to `fixtures/phase6`.
pub fn phase6_fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/phase6")
}
