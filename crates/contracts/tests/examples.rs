//! Spec example validation: valid examples pass; invalid examples fail at the
//! expected JSON Pointer.

use std::path::{Path, PathBuf};

use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::validator::Validator;
use serde_json::Value;

const COMMON: &str = "https://okpcb.dev/spec/v1/schemas/common.schema.json";
const PROJECT: &str = "https://okpcb.dev/spec/v1/schemas/project-snapshot.schema.json";
const PART_TYPE: &str = "https://okpcb.dev/spec/v1/schemas/part-type.schema.json";
const FOOTPRINT: &str = "https://okpcb.dev/spec/v1/schemas/footprint.schema.json";
const OPERATION_ENVELOPE: &str = "https://okpcb.dev/spec/v1/schemas/operation-envelope.schema.json";
const CHECKS: &str = "https://okpcb.dev/spec/v1/schemas/checks-envelope.schema.json";
const SPATIAL: &str = "https://okpcb.dev/spec/v1/schemas/spatial.schema.json";
const CLEARANCE: &str = "https://okpcb.dev/spec/v1/schemas/clearance.schema.json";
const BOARD: &str = "https://okpcb.dev/spec/v1/schemas/board.schema.json";

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/v1/examples")
}

fn load_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("read example")).expect("parse JSON")
}

const VALID: &[(&str, &str, &str)] = &[
    ("project-empty.json", PROJECT, "ProjectSnapshot"),
    ("project-populated.json", PROJECT, "ProjectSnapshot"),
    ("part-type.json", PART_TYPE, "PartType"),
    ("footprint.json", FOOTPRINT, "Footprint"),
    (
        "operation-envelope.json",
        OPERATION_ENVELOPE,
        "OperationEnvelope",
    ),
    ("checks-envelope.json", CHECKS, "ChecksEnvelope"),
    ("spatial-response.json", SPATIAL, "SpatialResponse"),
    ("clearance-response.json", CLEARANCE, "ClearanceResponse"),
];

const INVALID: &[(&str, &str, &str, &str)] = &[
    ("fractional-coordinate.json", COMMON, "PointUm", "/x_um"),
    ("unknown-property.json", BOARD, "Placement", "/position"),
    ("invalid-asset-digest.json", COMMON, "AssetRef", "/digest"),
    ("invalid-angle.json", BOARD, "Placement", "/rotation_mdeg"),
];

#[test]
fn valid_examples_validate() {
    let catalog = Catalog::load().expect("catalog");
    for (file, schema_id, def) in VALID {
        let validator = Validator::for_def(&catalog, schema_id, def).expect("compile schema");
        let doc = load_json(&examples_dir().join("valid").join(file));
        let issues = validator.validate(&doc);
        assert!(issues.is_empty(), "{file} must validate, got {issues:?}");
    }
}

#[test]
fn invalid_examples_fail_at_expected_pointer() {
    let catalog = Catalog::load().expect("catalog");
    for (file, schema_id, def, pointer) in INVALID {
        let validator = Validator::for_def(&catalog, schema_id, def).expect("compile schema");
        let doc = load_json(&examples_dir().join("invalid").join(file));
        let issues = validator.validate(&doc);
        assert!(!issues.is_empty(), "{file} must fail validation");
        assert!(
            issues.iter().any(|i| i.pointer == *pointer),
            "{file} must fail at `{pointer}`, got {:?}",
            issues
                .iter()
                .map(|i| i.pointer.as_str())
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn unresolved_pin_map_is_schema_valid_but_semantically_invalid() {
    // A pin/pad map referencing an undeclared pin is a semantic invariant that
    // JSON Schema cannot express; it is caught by the binding fixtures, not the
    // schema layer. The document itself is schema-valid.
    let catalog = Catalog::load().expect("catalog");
    let validator = Validator::for_def(&catalog, PART_TYPE, "PartType").expect("compile");
    let doc = load_json(
        &examples_dir()
            .join("invalid")
            .join("unresolved-pin-map.json"),
    );
    assert!(validator.validate(&doc).is_empty());
}
