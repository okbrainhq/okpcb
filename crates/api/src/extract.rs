//! Request-body extraction: parse, validate against the frozen schema, and
//! deserialize into the matching wire type.

use axum::body::Bytes;
use axum::response::Response;
use serde::de::DeserializeOwned;
use serde_json::Value;

use okpcb_contracts::validator::Validator;

use crate::error::{internal, schema_invalid};

/// Parse `bytes` into a `Value`, mapping malformed JSON to `422 SCHEMA_INVALID`.
///
/// The `Response` error is a ready-to-return HTTP response; boxing it for the
/// `result_large_err` lint would add noise for no benefit.
#[allow(clippy::result_large_err)]
fn parse(bytes: &[u8]) -> Result<Value, Response> {
    match serde_json::from_slice::<Value>(bytes) {
        Ok(value) => Ok(value),
        Err(e) => Err(schema_invalid(None, format!("malformed JSON: {e}"))),
    }
}

/// Parse, schema-validate, and deserialize a request body into `T`.
#[allow(clippy::result_large_err)]
pub fn extract<T>(bytes: &Bytes, validator: &Validator) -> Result<T, Response>
where
    T: DeserializeOwned,
{
    let value = extract_value(bytes, validator)?;
    serde_json::from_value(value).map_err(|e| internal(format!("deserialize: {e}")))
}

/// Parse and schema-validate a request body, returning the raw `Value`.
#[allow(clippy::result_large_err)]
pub fn extract_value(bytes: &Bytes, validator: &Validator) -> Result<Value, Response> {
    let value = parse(bytes)?;

    let issues = validator.validate(&value);
    if !issues.is_empty() {
        let pointer = issues.first().map(|i| i.pointer.clone());
        let message = issues
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join("; ");
        return Err(schema_invalid(pointer, message));
    }

    Ok(value)
}
