//! `okpcb-contracts` — OKPCB v1 contract artifacts and offline validation.
//!
//! This crate loads the checked-in JSON Schema catalog, resolves every `$ref`
//! offline (never touching the network), validates JSON documents, computes
//! RFC 8785 canonical JSON, and verifies immutable-asset SHA-256 digests.

pub mod canonical_json;
pub mod catalog;
pub mod error;
pub mod validator;
