//! Connectivity response wire types (mirrors `connectivity.schema.json`).

use serde::{Deserialize, Serialize};

use crate::wire::common::{PinRef, PointUm};

/// One physically connected conductive component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConductiveComponent {
    pub id: String,
    pub objects: Vec<String>,
    pub pins: Vec<PinRef>,
    pub pads: Vec<String>,
}

/// A physical short between two or more distinct net labels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortRecord {
    pub component_id: String,
    pub net_ids: Vec<String>,
    pub objects: Vec<String>,
    pub locations: Vec<PointUm>,
}

/// The connectivity response for one net.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectivityResponse {
    pub project_id: String,
    pub revision: u64,
    pub net_id: String,
    pub complete: bool,
    pub components: Vec<ConductiveComponent>,
    pub remaining_endpoints: Vec<crate::wire::common::PinRef>,
    pub shorts: Vec<ShortRecord>,
}
