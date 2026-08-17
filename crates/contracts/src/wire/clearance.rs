//! Clearance query and response wire types (mirrors `clearance.schema.json`).

use serde::{Deserialize, Serialize};

use crate::wire::common::PointUm;

/// A clearance probe: a point or a widened polyline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ClearanceProbe {
    Point { at: PointUm },
    Path { points: Vec<PointUm>, width_um: i64 },
}

/// A normalized clearance query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClearanceQuery {
    pub probe: ClearanceProbe,
    pub layers: Vec<String>,
    pub required_clearance_um: i64,
    pub net_id: Option<String>,
    pub ignore_objects: Vec<String>,
}

/// The nearest obstacle to a probe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NearestObstacle {
    pub object_ref: String,
    pub layer: String,
    pub probe_point: PointUm,
    pub obstacle_point: PointUm,
    pub actual_clearance_um: i64,
    pub overlap: bool,
}

/// A collision below the requested clearance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collision {
    pub object_ref: String,
    pub layer: String,
    pub point: PointUm,
}

/// The clearance query response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClearanceResponse {
    pub project_id: String,
    pub revision: u64,
    pub legal: bool,
    pub required_clearance_um: i64,
    pub actual_clearance_um: Option<i64>,
    pub nearest: Option<NearestObstacle>,
    pub collisions: Vec<Collision>,
}
