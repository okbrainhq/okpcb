//! Fixture discovery and manifest cross-checking.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

use crate::HarnessError;
use crate::case::Case;
use crate::target::Capability;

/// Positive (success) vs rejection (error) fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Positive,
    Rejection,
}

/// One manifest row.
#[derive(Debug, Clone, Deserialize)]
pub struct ManifestEntry {
    pub id: String,
    pub path: String,
    pub capability: Capability,
    pub required_by_build_item: i64,
    pub kind: Kind,
    pub result_schema: String,
}

/// The parsed manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub fixture_version: i64,
    pub fixtures: Vec<ManifestEntry>,
}

/// A discovered fixture: manifest row plus parsed fixture document.
#[derive(Debug, Clone)]
pub struct Fixture {
    pub entry: ManifestEntry,
    pub case: Case,
    /// The raw parsed fixture document, used for envelope validation so that
    /// `null` option fields are not invented by serde round-tripping.
    pub raw: Value,
}

impl Fixture {
    pub fn id(&self) -> &str {
        &self.case.id
    }
    pub fn capability(&self) -> Capability {
        self.case.capability
    }
    pub fn is_positive(&self) -> bool {
        self.case.is_positive()
    }
}

/// A complete, cross-checked fixture set.
#[derive(Debug, Clone)]
pub struct FixtureSet {
    pub fixtures: Vec<Fixture>,
}

impl FixtureSet {
    pub fn len(&self) -> usize {
        self.fixtures.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fixtures.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Fixture> {
        self.fixtures.iter()
    }
}

fn read_to_string(path: &Path) -> Result<String, HarnessError> {
    std::fs::read_to_string(path)
        .map_err(|source| HarnessError::io(path.display().to_string(), source))
}

fn parse_json<T: for<'de> Deserialize<'de>>(path: &Path, text: &str) -> Result<T, HarnessError> {
    serde_json::from_str(text)
        .map_err(|source| HarnessError::json(path.display().to_string(), source))
}

/// Load and cross-check the fixture set under `fixtures_dir` (which must
/// contain `manifest.json`).
pub fn load(fixtures_dir: &Path) -> Result<FixtureSet, HarnessError> {
    let manifest_path = fixtures_dir.join("manifest.json");
    let manifest_text = read_to_string(&manifest_path)?;
    let manifest: Manifest = parse_json(&manifest_path, &manifest_text)?;

    if manifest.fixture_version != 1 {
        return Err(HarnessError::Manifest {
            message: format!(
                "unsupported fixture_version {} (expected 1)",
                manifest.fixture_version
            ),
        });
    }

    let mut fixtures = Vec::with_capacity(manifest.fixtures.len());
    let mut seen_ids = HashSet::new();
    let mut seen_paths = HashSet::new();

    for entry in manifest.fixtures {
        if !seen_ids.insert(entry.id.clone()) {
            return Err(HarnessError::DuplicateId {
                id: entry.id.clone(),
            });
        }
        if !seen_paths.insert(entry.path.clone()) {
            return Err(HarnessError::DuplicatePath {
                path: entry.path.clone(),
            });
        }

        let file_path = fixtures_dir.join(&entry.path);
        let text = read_to_string(&file_path).map_err(|_| HarnessError::MissingFile {
            id: entry.id.clone(),
            path: entry.path.clone(),
        })?;
        let raw: Value = parse_json(&file_path, &text)?;
        let case: Case = serde_json::from_value(raw.clone())
            .map_err(|source| HarnessError::json(file_path.display().to_string(), source))?;

        // Cross-check the fixture document against its manifest row.
        if case.id != entry.id {
            return Err(HarnessError::Mismatch {
                id: entry.id.clone(),
                message: format!("fixture id `{}` != manifest id `{}`", case.id, entry.id),
            });
        }
        if case.capability != entry.capability {
            return Err(HarnessError::Mismatch {
                id: entry.id.clone(),
                message: format!(
                    "fixture capability `{}` != manifest capability `{}`",
                    case.capability, entry.capability
                ),
            });
        }
        let expected_kind = if case.is_positive() {
            Kind::Positive
        } else {
            Kind::Rejection
        };
        if entry.kind != expected_kind {
            return Err(HarnessError::Mismatch {
                id: entry.id.clone(),
                message: format!(
                    "manifest kind does not match fixture outcome (expected {:?})",
                    expected_kind
                ),
            });
        }

        fixtures.push(Fixture { entry, case, raw });
    }

    // Every listed file exists (already checked) — now assert no unlisted
    // fixture files remain on disk.
    let mut on_disk = Vec::new();
    collect_fixture_files(fixtures_dir, fixtures_dir, &mut on_disk)?;
    let listed: HashSet<PathBuf> = fixtures
        .iter()
        .map(|f| fixtures_dir.join(&f.entry.path))
        .collect();
    for path in on_disk {
        if !listed.contains(&path) {
            let rel = path
                .strip_prefix(fixtures_dir)
                .unwrap_or(&path)
                .display()
                .to_string();
            return Err(HarnessError::UnlistedFile { path: rel });
        }
    }

    Ok(FixtureSet { fixtures })
}

fn collect_fixture_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<PathBuf>,
) -> Result<(), HarnessError> {
    for entry in std::fs::read_dir(dir)
        .map_err(|source| HarnessError::io(dir.display().to_string(), source))?
    {
        let entry = entry.map_err(|source| HarnessError::io(dir.display().to_string(), source))?;
        let path = entry.path();
        if path.is_dir() {
            collect_fixture_files(root, &path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("json")
            && path.file_name().and_then(|n| n.to_str()) != Some("manifest.json")
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(".fixture.json"))
        {
            out.push(path);
        }
    }
    // `root` is kept for API symmetry; directory recursion is self-contained.
    let _ = root;
    Ok(())
}
