//! Read-model response wire types (mirrors `read-models.schema.json`).

use serde::{Deserialize, Serialize};

use crate::wire::board::{Board, Copper};
use crate::wire::circuit::{CircuitPart, Net, NetClass};

/// `GET /projects/:id/parts` response (`read-models.schema.json#/$defs/PartsResponse`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartsResponse {
    pub project_id: String,
    pub revision: u64,
    pub parts: Vec<CircuitPart>,
}

/// `GET /projects/:id/nets` response (`read-models.schema.json#/$defs/NetsResponse`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetsResponse {
    pub project_id: String,
    pub revision: u64,
    pub nets: Vec<Net>,
    pub net_classes: Vec<NetClass>,
}

/// `GET /projects/:id/board` response (`read-models.schema.json#/$defs/BoardResponse`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoardResponse {
    pub project_id: String,
    pub revision: u64,
    pub board: Board,
}

/// `GET /projects/:id/copper` response (`read-models.schema.json#/$defs/CopperResponse`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CopperResponse {
    pub project_id: String,
    pub revision: u64,
    pub copper: Copper,
}
