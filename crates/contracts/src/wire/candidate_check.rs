//! Candidate copper check wire types (mirrors `candidate-check.schema.json`).

use serde::{Deserialize, Serialize};

use crate::wire::clearance::Collision;
use crate::wire::copper::CandidateCopper;
use crate::wire::diagnostics::Diagnostic;

/// A candidate copper check request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateCheckRequest {
    pub candidates: Vec<CandidateCopper>,
    pub ignore_objects: Vec<String>,
    pub strict_rules: bool,
}

/// The connectivity delta introduced by a candidate batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectivityDelta {
    pub joined: Vec<Vec<String>>,
    pub split: Vec<Vec<String>>,
}

/// The candidate copper check response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CandidateCheckResponse {
    pub legal: bool,
    pub collisions: Vec<Collision>,
    pub diagnostics: Vec<Diagnostic>,
    pub connectivity_delta: ConnectivityDelta,
}
