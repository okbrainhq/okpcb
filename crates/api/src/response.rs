//! Canonical JSON HTTP responses.
//!
//! Axum's ordinary `Json<T>` is intentionally bypassed: every JSON body is
//! serialized to a `serde_json::Value`, canonicalized through
//! `okpcb-contracts`, and returned as canonical bytes with
//! `Content-Type: application/json`.

use axum::body::Body;
use axum::http::{StatusCode, header};
use axum::response::Response;
use serde::Serialize;
use serde_json::Value;

use okpcb_contracts::canonical_json::canonicalize;

/// Build a canonical JSON response from an already-constructed `Value`.
pub fn json(status: StatusCode, value: Value) -> Response {
    let bytes = canonicalize(&value).unwrap_or_else(|_| "{}".to_string());
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(bytes))
        .expect("static headers and body are valid")
}

/// Serialize a typed value and return it as canonical JSON.
pub fn json_typed<T: Serialize>(status: StatusCode, value: &T) -> Response {
    match serde_json::to_value(value) {
        Ok(v) => json(status, v),
        Err(_) => crate::error::internal("failed to serialize response"),
    }
}

/// A canonical JSON response with an `ETag` header.
pub fn json_with_etag<T: Serialize>(status: StatusCode, value: &T, etag: &str) -> Response {
    let mut response = json_typed(status, value);
    response.headers_mut().insert(
        header::ETAG,
        header::HeaderValue::from_str(etag).expect("etag is ascii"),
    );
    response
}

/// A `204 No Content` response.
pub fn no_content() -> Response {
    Response::builder()
        .status(StatusCode::NO_CONTENT)
        .body(Body::empty())
        .expect("static 204 is valid")
}
