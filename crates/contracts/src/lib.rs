//! `okpcb-contracts` — OKPCB v1 contract artifacts and offline validation.
//!
//! This crate loads the checked-in JSON Schema catalog, resolves every `$ref`
//! offline (never touching the network), validates JSON documents, computes
//! RFC 8785 canonical JSON, verifies immutable-asset SHA-256 digests, and
//! exposes the Serde wire types that mirror the frozen schemas.

pub mod asset_digest;
pub mod canonical_json;
pub mod catalog;
pub mod error;
pub mod schema_ids;
pub mod validator;
pub mod validators;
pub mod wire;
