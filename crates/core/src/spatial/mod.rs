//! Deterministic uniform-grid spatial index with an oversized-entry fallback,
//! plus the spatial query response builder.

pub mod query;

use std::collections::{BTreeMap, BTreeSet};

use okpcb_contracts::wire::SpatialKind;

use crate::units::Bounds;

/// Grid cell size in micrometres.
pub const CELL_UM: i64 = 2_000;
/// Entries spanning more cells than this go to the oversized set.
pub const MAX_CELLS_PER_ENTRY: i64 = 4_096;
/// Queries covering more cells than this fall back to a linear scan.
pub const MAX_ENUMERATED_QUERY_CELLS: i64 = 65_536;

/// A stable index key for one entry.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EntryKey {
    pub layer: String,
    pub object_ref: String,
    pub kind: SpatialKind,
    pub sub_index: u32,
}

/// One indexed spatial entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpatialEntry {
    pub object_ref: String,
    pub kind: SpatialKind,
    pub sub_index: u32,
    pub layer: String,
    pub bounds: Bounds,
    pub net_id: Option<String>,
}

fn floor_div(a: i64, b: i64) -> i64 {
    a.div_euclid(b)
}

fn cell_range(bounds: &Bounds) -> (i64, i64, i64, i64) {
    (
        floor_div(bounds.min_x, CELL_UM),
        floor_div(bounds.min_y, CELL_UM),
        floor_div(bounds.max_x, CELL_UM),
        floor_div(bounds.max_y, CELL_UM),
    )
}

fn cell_count(bounds: &Bounds) -> i64 {
    let (cx0, cy0, cx1, cy1) = cell_range(bounds);
    (cx1 - cx0 + 1).max(1) * (cy1 - cy0 + 1).max(1)
}

/// A uniform-grid spatial index keyed by layer.
#[derive(Debug, Clone, Default)]
pub struct SpatialIndex {
    layers: BTreeMap<String, LayerGrid>,
    entries: BTreeMap<EntryKey, SpatialEntry>,
}

#[derive(Debug, Clone, Default)]
struct LayerGrid {
    cells: BTreeMap<(i64, i64), BTreeSet<EntryKey>>,
    oversized: BTreeSet<EntryKey>,
}

impl SpatialIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, entry: SpatialEntry) {
        let key = EntryKey {
            layer: entry.layer.clone(),
            object_ref: entry.object_ref.clone(),
            kind: entry.kind,
            sub_index: entry.sub_index,
        };
        let grid = self.layers.entry(entry.layer.clone()).or_default();
        let count = cell_count(&entry.bounds);
        if count > MAX_CELLS_PER_ENTRY {
            grid.oversized.insert(key.clone());
        } else {
            let (cx0, cy0, cx1, cy1) = cell_range(&entry.bounds);
            for cx in cx0..=cx1 {
                for cy in cy0..=cy1 {
                    grid.cells.entry((cx, cy)).or_default().insert(key.clone());
                }
            }
        }
        self.entries.insert(key, entry);
    }

    pub fn remove(&mut self, layer: &str, object_ref: &str, kind: SpatialKind, sub_index: u32) {
        let key = EntryKey {
            layer: layer.to_string(),
            object_ref: object_ref.to_string(),
            kind,
            sub_index,
        };
        if let Some(entry) = self.entries.remove(&key)
            && let Some(grid) = self.layers.get_mut(layer)
        {
            if grid.oversized.remove(&key) {
                // removed from oversized
            } else {
                let (cx0, cy0, cx1, cy1) = cell_range(&entry.bounds);
                for cx in cx0..=cx1 {
                    for cy in cy0..=cy1 {
                        if let Some(cell) = grid.cells.get_mut(&(cx, cy)) {
                            cell.remove(&key);
                            if cell.is_empty() {
                                grid.cells.remove(&(cx, cy));
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn clear(&mut self) {
        self.layers.clear();
        self.entries.clear();
    }

    /// Whether the index is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Query entries on `layer` whose closed bounds intersect `query`.
    pub fn query_layer(&self, layer: &str, query: &Bounds) -> Vec<&SpatialEntry> {
        let mut keys: Vec<EntryKey> = Vec::new();
        if let Some(grid) = self.layers.get(layer) {
            let count = cell_count(query);
            if count > MAX_ENUMERATED_QUERY_CELLS {
                // Fall back to a linear scan of this layer's entries.
                keys.extend(grid.oversized.iter().cloned());
                for cell in grid.cells.values() {
                    keys.extend(cell.iter().cloned());
                }
            } else {
                keys.extend(grid.oversized.iter().cloned());
                let (cx0, cy0, cx1, cy1) = cell_range(query);
                for cx in cx0..=cx1 {
                    for cy in cy0..=cy1 {
                        if let Some(cell) = grid.cells.get(&(cx, cy)) {
                            keys.extend(cell.iter().cloned());
                        }
                    }
                }
            }
        }
        keys.sort();
        keys.dedup();
        keys.iter()
            .filter_map(|k| self.entries.get(k))
            .filter(|e| bounds_intersect(&e.bounds, query))
            .collect()
    }

    /// Query entries across `layers` whose closed bounds intersect `query`,
    /// returning them deterministically sorted by `(layer, object_ref, kind, sub_index)`.
    pub fn query(&self, query: &Bounds, layers: &[String]) -> Vec<&SpatialEntry> {
        let mut out = Vec::new();
        for layer in layers {
            out.extend(self.query_layer(layer, query));
        }
        out.sort_by(|a, b| {
            a.layer
                .cmp(&b.layer)
                .then_with(|| a.object_ref.cmp(&b.object_ref))
                .then_with(|| a.kind.cmp(&b.kind))
                .then_with(|| a.sub_index.cmp(&b.sub_index))
        });
        out
    }

    /// All entries (deterministically ordered), for tests and brute-force
    /// comparison.
    pub fn all(&self) -> Vec<&SpatialEntry> {
        let mut out: Vec<&SpatialEntry> = self.entries.values().collect();
        out.sort_by(|a, b| {
            a.layer
                .cmp(&b.layer)
                .then_with(|| a.object_ref.cmp(&b.object_ref))
                .then_with(|| a.kind.cmp(&b.kind))
                .then_with(|| a.sub_index.cmp(&b.sub_index))
        });
        out
    }
}

/// Whether two closed bounds boxes intersect.
pub fn bounds_intersect(a: &Bounds, b: &Bounds) -> bool {
    a.min_x <= b.max_x && b.min_x <= a.max_x && a.min_y <= b.max_y && b.min_y <= a.max_y
}
