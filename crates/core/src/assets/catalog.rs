//! Pure in-memory immutable-asset catalog.
//!
//! Populated eagerly by persistence before the reducer, ERC, or projections run.
//! The core never performs I/O to resolve assets.

use std::collections::BTreeMap;

use okpcb_contracts::wire::{AssetRef, Footprint, PartType};
use serde_json::Value;

/// The two independently addressable immutable-asset kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AssetKind {
    PartType,
    Footprint,
}

impl AssetKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AssetKind::PartType => "part_type",
            AssetKind::Footprint => "footprint",
        }
    }
}

/// Exact catalog key: `(kind, id, version)`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetKey {
    pub kind: AssetKind,
    pub id: String,
    pub version: u64,
}

/// An immutable, exact-asset catalog keyed by `(kind, id, version)`.
///
/// Resolution by an [`AssetRef`] additionally verifies that the stored asset's
/// declared `digest` matches the requested digest, so an asset can only resolve
/// to its exact content.
#[derive(Debug, Clone, Default)]
pub struct AssetCatalog {
    assets: BTreeMap<AssetKey, Value>,
}

impl AssetCatalog {
    pub fn new() -> Self {
        Self {
            assets: BTreeMap::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }

    pub fn len(&self) -> usize {
        self.assets.len()
    }

    /// Insert an asset by exact `(kind, id, version)`.
    pub fn insert(&mut self, kind: AssetKind, id: &str, version: u64, asset: Value) {
        self.assets.insert(
            AssetKey {
                kind,
                id: id.to_string(),
                version,
            },
            asset,
        );
    }

    /// Raw lookup by `(kind, id, version)`, without digest verification.
    pub fn get(&self, kind: AssetKind, id: &str, version: u64) -> Option<&Value> {
        self.assets.get(&AssetKey {
            kind,
            id: id.to_string(),
            version,
        })
    }

    /// Exact resolution by `{id, version, digest}`. Returns `None` when the
    /// asset is absent or its declared digest does not match the reference.
    pub fn resolve(&self, kind: AssetKind, r: &AssetRef) -> Option<&Value> {
        let asset = self.get(kind, &r.id, r.version)?;
        if asset.get("digest").and_then(Value::as_str) == Some(r.digest.as_str()) {
            Some(asset)
        } else {
            None
        }
    }

    /// Resolve an exact part type reference into its typed form.
    pub fn resolve_part_type(&self, r: &AssetRef) -> Option<PartType> {
        let value = self.resolve(AssetKind::PartType, r)?;
        serde_json::from_value(value.clone()).ok()
    }

    /// Resolve an exact footprint reference into its typed form.
    pub fn resolve_footprint(&self, r: &AssetRef) -> Option<Footprint> {
        let value = self.resolve(AssetKind::Footprint, r)?;
        serde_json::from_value(value.clone()).ok()
    }
}
