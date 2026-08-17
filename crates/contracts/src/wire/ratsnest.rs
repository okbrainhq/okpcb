//! Ratsnest response wire types (mirrors `ratsnest.schema.json`).

use serde::{Deserialize, Serialize};

use crate::wire::common::PointUm;

/// One airwire (an unrouted inter-component connection).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Airwire {
    pub net_id: String,
    pub from: PointUm,
    pub to: PointUm,
    pub length_um: i64,
}

/// The ratsnest response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RatsnestResponse {
    pub project_id: String,
    pub revision: u64,
    pub airwires: Vec<Airwire>,
}
