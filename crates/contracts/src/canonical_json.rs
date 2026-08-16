//! RFC 8785 (JCS) canonical JSON for asset digests.
//!
//! The v1 contract stores no floating-point values, so canonicalization is
//! deliberately strict: any JSON number that is not an exact integer is
//! rejected. Object keys are emitted in ascending code-point order (identical
//! to RFC 8785's UTF-16 code-unit order for the ASCII identifiers used here).

use serde_json::{Map, Number, Value};

use crate::error::ContractError;

/// Compute an immutable-asset digest: lowercase `sha256:` plus the SHA-256 of
/// the RFC 8785 canonical JSON with the top-level `digest` property omitted.
pub fn asset_digest(value: &Value) -> Result<String, ContractError> {
    let mut v = value.clone();
    if let Value::Object(map) = &mut v {
        map.remove("digest");
    }
    let canonical = canonicalize(&v)?;
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(canonical.as_bytes());
    let hash = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in hash {
        use std::fmt::Write;
        write!(&mut hex, "{b:02x}").expect("write hex");
    }
    Ok(format!("sha256:{hex}"))
}

/// Return the canonical JSON serialization of `value`.
///
/// Object keys are sorted, integers are preserved verbatim, and any
/// non-integer number is an error (the v1 contract forbids floats).
pub fn canonicalize(value: &Value) -> Result<String, ContractError> {
    let canonical = canonical_value(value)?;
    serde_json::to_string(&canonical).map_err(|e| ContractError::Canonical(e.to_string()))
}

/// Recursively build a canonical `Value`: sorted object keys, preserved array
/// order, integer-only numbers.
pub fn canonical_value(value: &Value) -> Result<Value, ContractError> {
    match value {
        Value::Null | Value::Bool(_) | Value::String(_) => Ok(value.clone()),
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                // Normalize to a canonical integer token. serde_json already
                // renders i64/u64 without exponent or fractional part.
                Ok(Value::Number(n.clone()))
            } else {
                Err(ContractError::Canonical(format!(
                    "non-integer number `{n}` is not allowed in canonical JSON"
                )))
            }
        }
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(canonical_value(item)?);
            }
            Ok(Value::Array(out))
        }
        Value::Object(map) => {
            // Map is BTreeMap-backed, so insertion is already sorted by key.
            let mut out: Map<String, Value> = Map::new();
            for (k, v) in map {
                out.insert(k.clone(), canonical_value(v)?);
            }
            Ok(Value::Object(out))
        }
    }
}

/// Validate that `value` contains only integers (no floats). Used by tests to
/// assert the "no floats in persisted geometry" invariant directly.
pub fn is_integer_only(value: &Value) -> bool {
    match value {
        Value::Number(n) => n.is_i64() || n.is_u64(),
        Value::Array(items) => items.iter().all(is_integer_only),
        Value::Object(map) => map.values().all(is_integer_only),
        _ => true,
    }
}

/// Serialize a number as an integer token, panicking on floats. This is a
/// strict helper for hand-built fixtures.
pub fn integer_token(n: i64) -> Number {
    Number::from(n)
}
