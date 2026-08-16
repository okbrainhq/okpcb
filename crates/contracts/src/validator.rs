//! Offline schema validation using the checked-in catalog.

use jsonschema::Validator as JsValidator;
use serde_json::Value;

use crate::catalog::Catalog;
use crate::error::{ContractError, ValidationIssue};

/// A compiled validator bound to one schema in the catalog.
#[derive(Debug)]
pub struct Validator {
    schema_id: String,
    inner: JsValidator,
}

impl Validator {
    /// Compile a validator for the schema identified by `schema_id`, resolving
    /// every `$ref` against the offline catalog (no network).
    pub fn new(catalog: &Catalog, schema_id: &str) -> Result<Self, ContractError> {
        let schema = catalog
            .schema(schema_id)
            .ok_or_else(|| ContractError::UnknownSchema {
                id: schema_id.to_string(),
            })?;

        let inner = jsonschema::options()
            .with_retriever(catalog.retriever())
            .build(schema)
            .map_err(|source| ContractError::CompileSchema {
                id: schema_id.to_string(),
                source,
            })?;

        Ok(Self {
            schema_id: schema_id.to_string(),
            inner,
        })
    }

    /// Validate `instance`, returning the list of issues (empty means valid).
    pub fn validate(&self, instance: &Value) -> Vec<ValidationIssue> {
        self.inner
            .iter_errors(instance)
            .map(|item| ValidationIssue {
                pointer: item.instance_path().to_string(),
                message: item.to_string(),
            })
            .collect()
    }

    /// True when `instance` is valid.
    pub fn is_valid(&self, instance: &Value) -> bool {
        self.inner.is_valid(instance)
    }

    /// The schema `$id` this validator is bound to.
    pub fn schema_id(&self) -> &str {
        &self.schema_id
    }

    /// Compile a validator for an arbitrary (possibly inline) schema value.
    /// `$ref` values within `schema` are resolved against the offline catalog.
    pub fn from_schema(catalog: &Catalog, schema: &Value) -> Result<Self, ContractError> {
        let inner = jsonschema::options()
            .with_retriever(catalog.retriever())
            .build(schema)
            .map_err(|source| ContractError::CompileSchema {
                id: "(inline)".to_string(),
                source,
            })?;
        Ok(Self {
            schema_id: "(inline)".to_string(),
            inner,
        })
    }

    /// Compile a validator for a named `$def` inside the schema identified by
    /// `schema_id`. Same-document and cross-document `$ref` values both resolve
    /// through the offline catalog.
    pub fn for_def(
        catalog: &Catalog,
        schema_id: &str,
        def_name: &str,
    ) -> Result<Self, ContractError> {
        let wrapper = serde_json::json!({ "$ref": format!("{schema_id}#/$defs/{def_name}") });
        let inner = jsonschema::options()
            .with_retriever(catalog.retriever())
            .build(&wrapper)
            .map_err(|source| ContractError::CompileSchema {
                id: format!("{schema_id}#/$defs/{def_name}"),
                source,
            })?;
        Ok(Self {
            schema_id: format!("{schema_id}#/$defs/{def_name}"),
            inner,
        })
    }
}

/// Assert that every schema in the catalog compiles (i.e. passes its declared
/// metaschema) and resolves all `$ref` values offline.
pub fn check_catalog(catalog: &Catalog) -> Result<(), ContractError> {
    for id in catalog.ids() {
        Validator::new(catalog, id)?;
    }
    Ok(())
}
