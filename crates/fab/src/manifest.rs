//! Ordered artifact manifest (name, byte length, sha256) for tests/reporting.
//!
//! This manifest is internal bookkeeping; it is never shipped to the fabricator.

use okpcb_contracts::asset_digest::sha256_hex;

/// One ordered artifact record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry {
    pub name: String,
    pub byte_len: usize,
    pub sha256: String,
}

/// An ordered manifest of emitted artifacts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArtifactManifest {
    pub entries: Vec<ManifestEntry>,
}

impl ArtifactManifest {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record one artifact in order.
    pub fn push(&mut self, name: impl Into<String>, bytes: &[u8]) {
        self.entries.push(ManifestEntry {
            name: name.into(),
            byte_len: bytes.len(),
            sha256: sha256_hex(bytes),
        });
    }
}
