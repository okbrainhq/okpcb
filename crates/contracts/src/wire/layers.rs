//! Layer wire types (mirrors `layers.schema.json`).

use serde::{Deserialize, Serialize};

/// One copper layer in a stackup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StackupLayer {
    pub name: String,
    pub kind: String,
    pub thickness_um: i64,
}

/// The board stackup: thickness plus an ordered copper-layer sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stackup {
    pub board_thickness_um: i64,
    pub layers: Vec<StackupLayer>,
}

impl Default for Stackup {
    fn default() -> Self {
        Self {
            board_thickness_um: 1600,
            layers: Vec::new(),
        }
    }
}

impl Stackup {
    /// The ordered copper-layer names (front to back), e.g. `["F.Cu", "B.Cu"]`.
    pub fn layer_names(&self) -> Vec<String> {
        self.layers.iter().map(|l| l.name.clone()).collect()
    }
}
