//! `okpcb-conformance` — conformance fixture harness.

pub mod case;
pub mod compare;
pub mod discover;
pub mod phase3;
pub mod phase4;
pub mod phase5;
pub mod phase6;
pub mod report;
pub mod runner;
pub mod target;

use thiserror::Error;

/// Errors produced by the conformance harness.
#[derive(Debug, Error)]
pub enum HarnessError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("JSON parse error at {path}: {source}")]
    Json {
        path: String,
        #[source]
        source: serde_json::Error,
    },

    #[error("invalid manifest: {message}")]
    Manifest { message: String },

    #[error("duplicate fixture id `{id}`")]
    DuplicateId { id: String },

    #[error("duplicate fixture path `{path}`")]
    DuplicatePath { path: String },

    #[error("manifest entry `{id}` references missing file `{path}`")]
    MissingFile { id: String, path: String },

    #[error("fixture file `{path}` is not listed in the manifest")]
    UnlistedFile { path: String },

    #[error("manifest/fixture mismatch for `{id}`: {message}")]
    Mismatch { id: String, message: String },

    #[error("validation failed for fixture `{id}`: {message}")]
    Validation { id: String, message: String },

    #[error("target `{target}` does not support required capability `{capability}`")]
    MissingCapability { target: String, capability: String },

    #[error("fixture `{id}` failed: {message}")]
    FixtureFailed { id: String, message: String },

    #[error("{0}")]
    Other(String),
}

impl HarnessError {
    pub fn io(path: impl Into<String>, source: std::io::Error) -> Self {
        HarnessError::Io {
            path: path.into(),
            source,
        }
    }

    pub fn json(path: impl Into<String>, source: serde_json::Error) -> Self {
        HarnessError::Json {
            path: path.into(),
            source,
        }
    }
}
