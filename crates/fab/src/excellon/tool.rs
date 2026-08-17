//! Canonical drill/slot tool allocation (plan §9.3).

use crate::error::FabError;
use crate::snapshot::FabDrill;

/// A finished drill diameter or slot width in micrometres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ToolDiameter(pub i64);

/// A deterministic tool table: unique diameters sorted ascending, `T01` upward.
#[derive(Debug, Clone)]
pub struct ToolTable {
    /// `diameter_um -> tool number (1-based)`.
    pub tools: Vec<(i64, usize)>,
}

impl ToolTable {
    /// Build the tool table from a feature list. Rejects more than 999 tools.
    pub fn build(features: &[FabDrill]) -> Result<Self, FabError> {
        let mut diameters: Vec<i64> = Vec::new();
        for f in features {
            if let Some((_, d)) = &f.round {
                diameters.push(*d);
            } else if let Some(s) = &f.slot {
                diameters.push(s.width_um);
            }
        }
        diameters.sort_unstable();
        diameters.dedup();
        if diameters.len() > 999 {
            return Err(FabError::new(
                "FAB_EXCELLON_TOOL_LIMIT",
                "more than 999 unique drill tools",
            ));
        }
        Ok(ToolTable {
            tools: diameters
                .into_iter()
                .enumerate()
                .map(|(i, d)| (d, i + 1))
                .collect(),
        })
    }

    /// The tool number for a diameter.
    pub fn number_for(&self, diameter: i64) -> usize {
        self.tools
            .iter()
            .find(|(d, _)| *d == diameter)
            .map(|(_, n)| *n)
            .expect("tool diameter in table")
    }
}

/// The source kind rank used to order coincident features deterministically.
pub fn source_rank(f: &FabDrill) -> u8 {
    // Via drills sort before pad drills for equal coordinates.
    if f.object_ref.contains(":pad:") { 1 } else { 0 }
}
