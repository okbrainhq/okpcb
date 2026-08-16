//! The checked-in v1 schema catalog.
//!
//! `spec/v1/schema-catalog.json` maps every canonical `$id` to a
//! repository-relative path. This module loads that catalog plus each schema
//! document, verifies that every `$id` is unique and matches the catalog key,
//! and exposes an offline retriever used by [`crate::validator`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use jsonschema::Retrieve;
use serde_json::Value;

use crate::error::ContractError;

/// Absolute path to the repository root, derived at compile time so the
/// catalog is found regardless of the process working directory.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Path to `spec/v1` (the directory that contains `schema-catalog.json`).
fn spec_v1_dir() -> PathBuf {
    repo_root().join("spec").join("v1")
}

fn read_to_string(path: &Path) -> Result<String, ContractError> {
    std::fs::read_to_string(path).map_err(|source| ContractError::ReadCatalog {
        path: path.to_path_buf(),
        source,
    })
}

fn parse_json(path: &Path, text: &str) -> Result<Value, ContractError> {
    serde_json::from_str(text).map_err(|source| ContractError::ParseJson {
        path: path.to_path_buf(),
        source,
    })
}

/// The loaded, verified v1 schema catalog.
#[derive(Debug)]
pub struct Catalog {
    /// Canonical `$id` → parsed schema document.
    schemas: BTreeMap<String, Value>,
    /// Canonical `$id` → repository-relative path (from the catalog file).
    paths: BTreeMap<String, String>,
    /// Canonical `$id`s, in catalog order.
    ids: Vec<String>,
}

impl Catalog {
    /// Load the catalog from `spec/v1/schema-catalog.json` and every schema it
    /// references. Fails on duplicate IDs/paths, missing files, and any
    /// `$id`/key mismatch.
    pub fn load() -> Result<Self, ContractError> {
        let catalog_path = spec_v1_dir().join("schema-catalog.json");
        let catalog_text = read_to_string(&catalog_path)?;
        let catalog: Value = parse_json(&catalog_path, &catalog_text)?;

        let obj = catalog
            .as_object()
            .ok_or_else(|| ContractError::InvalidCatalog {
                message: "schema-catalog.json must be a JSON object".to_string(),
            })?;

        let mut schemas = BTreeMap::new();
        let mut paths = BTreeMap::new();
        let mut ids = Vec::new();

        for (id, rel) in obj {
            let rel = rel
                .as_str()
                .ok_or_else(|| ContractError::InvalidCatalog {
                    message: format!("catalog value for `{id}` must be a string path"),
                })?
                .to_string();

            if paths.contains_key(&rel) {
                return Err(ContractError::DuplicatePath { path: rel });
            }
            if schemas.contains_key(id) {
                return Err(ContractError::DuplicateId { id: id.clone() });
            }

            let schema_path = spec_v1_dir().join(&rel);
            let schema_text = read_to_string(&schema_path)?;
            let schema: Value = parse_json(&schema_path, &schema_text)?;

            let declared = schema
                .get("$id")
                .and_then(Value::as_str)
                .ok_or_else(|| ContractError::MissingId { id: id.clone() })?;

            if declared != id {
                return Err(ContractError::IdMismatch {
                    key: id.clone(),
                    declared: declared.to_string(),
                });
            }

            schemas.insert(id.clone(), schema);
            paths.insert(id.clone(), rel);
            ids.push(id.clone());
        }

        if schemas.is_empty() {
            return Err(ContractError::InvalidCatalog {
                message: "schema-catalog.json is empty".to_string(),
            });
        }

        Ok(Self {
            schemas,
            paths,
            ids,
        })
    }

    /// All canonical `$id`s in catalog order.
    pub fn ids(&self) -> &[String] {
        &self.ids
    }

    /// The parsed schema document for a canonical `$id`.
    pub fn schema(&self, id: &str) -> Option<&Value> {
        self.schemas.get(id)
    }

    /// The repository-relative path for a canonical `$id`.
    pub fn path(&self, id: &str) -> Option<&str> {
        self.paths.get(id).map(String::as_str)
    }

    /// A `jsonschema` retriever that resolves external `$ref` values against
    /// this catalog without any network access.
    pub fn retriever(&self) -> CatalogRetriever {
        CatalogRetriever {
            schemas: Arc::new(self.schemas.clone()),
        }
    }
}

/// Offline [`Retrieve`] implementation backed by the checked-in catalog.
///
/// `jsonschema` asks for a resource document by URI; any JSON-Pointer fragment
/// is resolved by the referencing engine after the document is returned.
#[derive(Debug, Clone)]
pub struct CatalogRetriever {
    schemas: Arc<BTreeMap<String, Value>>,
}

impl CatalogRetriever {
    fn lookup(&self, uri: &str) -> Option<Value> {
        // Try the exact URI first, then the URI with any fragment stripped.
        if let Some(v) = self.schemas.get(uri) {
            return Some(v.clone());
        }
        let base = uri.split('#').next().unwrap_or(uri);
        self.schemas.get(base).cloned()
    }
}

impl Retrieve for CatalogRetriever {
    fn retrieve(
        &self,
        uri: &jsonschema::Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        let key = uri.as_str();
        self.lookup(key).ok_or_else(|| {
            ContractError::UnresolvedReference {
                uri: key.to_string(),
            }
            .into()
        })
    }
}
