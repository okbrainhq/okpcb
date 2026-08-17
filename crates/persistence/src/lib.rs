//! `okpcb-persistence` — SQLite operation log, idempotency, snapshots, asset
//! storage, and project leases for OKPCB v1.
//!
//! All domain types come from `okpcb-contracts::wire`; the pure reducer comes
//! from `okpcb-core`. This crate owns the database, transactions, hashing, and
//! replay, and exposes a synchronous [`repository::Repository`] that the HTTP
//! layer calls through `spawn_blocking`.

pub mod analysis;
pub mod assets;
pub mod clock;
pub mod error;
pub mod migrations;
pub mod project_assets;
pub mod repository;
pub mod restore;
pub mod sqlite;

pub use clock::{Clock, ManualClock, SystemClock};
pub use error::PersistenceError;
pub use repository::{CommitOutcome, ProjectIdGenerator, Repository};
pub use sqlite::SqliteStore;

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::validator::Validator;
use serde_json::Value;

/// Assert `value` validates against `validator`, mapping any issue to an
/// internal fault (stored/candidate data is never a client 4xx).
pub(crate) fn assert_valid(validator: &Validator, value: &Value) -> Result<(), PersistenceError> {
    let issues = validator.validate(value);
    if issues.is_empty() {
        Ok(())
    } else {
        Err(PersistenceError::Internal(format!(
            "data failed schema validation: {}",
            issues
                .iter()
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join("; ")
        )))
    }
}

/// SHA-256 of `bytes` as a raw 32-byte array.
pub(crate) fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Lowercase hex encoding of raw bytes.
pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(&mut s, "{b:02x}").expect("write hex");
    }
    s
}

/// Canonical JSON bytes of `value` (RFC 8785, integer-only).
pub(crate) fn canonical_bytes(value: &Value) -> Result<Vec<u8>, PersistenceError> {
    let canonical = canonicalize(value).map_err(PersistenceError::internal)?;
    Ok(canonical.into_bytes())
}
