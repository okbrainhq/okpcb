//! Immutable-asset digest computation and verification.
//!
//! The digest of an asset is the lowercase `sha256:` prefix plus the SHA-256 of
//! the RFC 8785 canonical JSON of the complete asset with **only** the top-level
//! `digest` property omitted. Object keys use RFC 8785 ordering, arrays retain
//! submitted order, strings are not normalized, and non-integer numbers are
//! rejected (the v1 contract forbids floats).

use serde_json::Value;

use crate::canonical_json::canonicalize;
use crate::error::ContractError;

/// Compute the immutable-asset digest of `asset` (top-level `digest` omitted).
pub fn compute_asset_digest(asset: &Value) -> Result<String, ContractError> {
    let mut without = asset.clone();
    if let Value::Object(map) = &mut without {
        map.remove("digest");
    }
    let canonical = canonicalize(&without)?;
    Ok(format!("sha256:{}", sha256_hex(canonical.as_bytes())))
}

/// Verify that the asset's declared top-level `digest` matches its content.
pub fn verify_asset_digest(asset: &Value) -> Result<(), ContractError> {
    let declared = asset.get("digest").and_then(Value::as_str).ok_or_else(|| {
        ContractError::InvalidAssetDigest {
            reason: "missing top-level `digest`".to_string(),
        }
    })?;
    let actual = compute_asset_digest(asset)?;
    if declared == actual {
        Ok(())
    } else {
        Err(ContractError::InvalidAssetDigest {
            reason: format!("declared `{declared}` != computed `{actual}`"),
        })
    }
}

/// The RFC 8785 canonical bytes of the **complete** asset (including `digest`).
///
/// This is the byte sequence persisted for exact-version reads and hashed a
/// second time for database-corruption detection.
pub fn canonical_asset_bytes(asset: &Value) -> Result<Vec<u8>, ContractError> {
    let canonical = canonicalize(asset)?;
    Ok(canonical.into_bytes())
}

/// Lowercase hexadecimal SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        write!(&mut out, "{b:02x}").expect("write hex");
    }
    out
}
