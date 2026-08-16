//! Scalar wire types and shared constants (mirrors `common.schema.json`).
//!
//! This module also owns the reversible base64url token helpers shared by the
//! ERC engine (object references) and the wiring projection (DOM identifiers).

use base64::Engine;
use serde::{Deserialize, Serialize};

/// Maximum persisted revision per the frozen v1 contract (`2^53 - 1`).
pub const MAX_REVISION: u64 = 9_007_199_254_740_991;

/// A stable identifier (`StableId`). The frozen schema validates the shape.
pub type StableId = String;

/// An object reference (`ObjectRef`). The frozen schema validates the shape.
pub type ObjectRef = String;

/// An exact immutable-asset reference (`AssetRef`): `{id, version, digest}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetRef {
    pub id: String,
    pub version: u64,
    pub digest: String,
}

/// A logical pin reference (`PinRef`): `{part_id, pin_number}`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PinRef {
    pub part_id: String,
    pub pin_number: String,
}

/// base64url (URL-safe alphabet, no padding) of `bytes`.
pub fn b64url_no_pad(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// The reversible pin object-reference token:
/// `{part_id}:pin:b64_{base64url_no_padding(pin_number UTF-8)}`.
pub fn pin_object_ref(part_id: &str, pin_number: &str) -> String {
    format!("{part_id}:pin:b64_{}", b64url_no_pad(pin_number.as_bytes()))
}

/// The reversible pad object-reference token:
/// `{part_id}:pad:b64_{base64url_no_padding(pad_number UTF-8)}`.
pub fn pad_object_ref(part_id: &str, pad_number: &str) -> String {
    format!("{part_id}:pad:b64_{}", b64url_no_pad(pad_number.as_bytes()))
}

/// A project-domain identifier encoded for use as an SVG/DOM id
/// (`base64url_without_padding` of the UTF-8 bytes).
pub fn dom_token(value: &str) -> String {
    b64url_no_pad(value.as_bytes())
}
