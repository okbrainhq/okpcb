//! Phase 6 fixture discovery and manifest cross-checking.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::HarnessError;
use crate::phase6::case::{Phase6Capability, Phase6Case};

#[derive(Debug, Clone, Deserialize)]
pub struct ManifestEntry {
    pub id: String,
    pub path: String,
    pub kind: Phase6Capability,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub fixture_version: i64,
    pub cases: Vec<ManifestEntry>,
}

#[derive(Debug, Clone)]
pub struct Phase6Fixture {
    pub entry: ManifestEntry,
    pub case: Phase6Case,
    pub dir: PathBuf,
}

#[derive(Debug, Clone)]
pub struct Phase6FixtureSet {
    pub fixtures: Vec<Phase6Fixture>,
}

impl Phase6FixtureSet {
    pub fn len(&self) -> usize {
        self.fixtures.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fixtures.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Phase6Fixture> {
        self.fixtures.iter()
    }
}

fn read_to_string(path: &Path) -> Result<String, HarnessError> {
    std::fs::read_to_string(path)
        .map_err(|source| HarnessError::io(path.display().to_string(), source))
}

/// Load and cross-check the Phase 6 fixture set under `fixtures_dir`.
pub fn load(fixtures_dir: &Path) -> Result<Phase6FixtureSet, HarnessError> {
    let manifest_path = fixtures_dir.join("manifest.json");
    let manifest_text = read_to_string(&manifest_path)?;
    let manifest: Manifest = serde_json::from_str(&manifest_text)
        .map_err(|source| HarnessError::json(manifest_path.display().to_string(), source))?;

    if manifest.fixture_version != 1 {
        return Err(HarnessError::Manifest {
            message: format!("unsupported fixture_version {}\n", manifest.fixture_version),
        });
    }

    let mut fixtures = Vec::with_capacity(manifest.cases.len());
    let mut seen = HashSet::new();
    for entry in manifest.cases {
        if !seen.insert(entry.id.clone()) {
            return Err(HarnessError::DuplicateId { id: entry.id });
        }
        let file_path = fixtures_dir.join(&entry.path);
        let text = read_to_string(&file_path).map_err(|_| HarnessError::MissingFile {
            id: entry.id.clone(),
            path: entry.path.clone(),
        })?;
        let case: Phase6Case = serde_json::from_str(&text)
            .map_err(|source| HarnessError::json(file_path.display().to_string(), source))?;
        if case.id != entry.id {
            return Err(HarnessError::Mismatch {
                id: entry.id.clone(),
                message: format!("case id `{}` != manifest id `{}`", case.id, entry.id),
            });
        }
        if case.kind != entry.kind {
            return Err(HarnessError::Mismatch {
                id: entry.id.clone(),
                message: "case kind does not match manifest kind".to_string(),
            });
        }
        fixtures.push(Phase6Fixture {
            entry,
            case,
            dir: fixtures_dir.to_path_buf(),
        });
    }

    Ok(Phase6FixtureSet { fixtures })
}
