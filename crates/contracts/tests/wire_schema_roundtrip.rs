//! Wire-type round-trips against the frozen schemas.
//!
//! Every wire type must (de)serialize to canonical JSON that validates against
//! its frozen schema, and must round-trip without inventing or dropping fields.

use std::path::{Path, PathBuf};

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::schema_ids;
use okpcb_contracts::validator::Validator;
use okpcb_contracts::wire::{
    DiagnosticDelta, ErrorBody, ErrorEnvelope, HistoryResponse, LeaseRequest, LeaseState,
    OperationEnvelope, OperationItemResult, OperationResult, ProjectSnapshot,
};
use serde_json::{Value, json};

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/v1/examples")
}

fn load_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("read example")).expect("parse JSON")
}

fn for_def(catalog: &Catalog, id: &str, def: &str) -> Validator {
    Validator::for_def(catalog, id, def).expect("compile schema")
}

fn assert_valid(validator: &Validator, doc: &Value) {
    let issues = validator.validate(doc);
    assert!(issues.is_empty(), "must validate, got {issues:?}");
}

fn assert_round_trips<T>(value: &T, original: &Value)
where
    T: serde::Serialize + for<'de> serde::Deserialize<'de>,
{
    let out = serde_json::to_value(value).expect("serialize");
    assert_eq!(
        canonicalize(&out).expect("canonical out"),
        canonicalize(original).expect("canonical original"),
        "round-trip must be byte-identical after canonicalization"
    );
    let back: T = serde_json::from_value(out).expect("deserialize back");
    let again = serde_json::to_value(&back).expect("serialize again");
    assert_eq!(
        canonicalize(&again).expect("canonical again"),
        canonicalize(original).expect("canonical original"),
        "second round-trip must be stable"
    );
}

#[test]
fn operation_envelope_example_round_trips() {
    let catalog = Catalog::load().expect("catalog");
    let validator = for_def(
        &catalog,
        schema_ids::OPERATION_ENVELOPE,
        "OperationEnvelope",
    );
    let doc = load_json(&examples_dir().join("valid/operation-envelope.json"));
    assert_valid(&validator, &doc);

    let env: OperationEnvelope = serde_json::from_value(doc.clone()).expect("deserialize");
    assert_round_trips(&env, &doc);
}

#[test]
fn empty_project_example_round_trips() {
    let catalog = Catalog::load().expect("catalog");
    let validator = for_def(&catalog, schema_ids::PROJECT_SNAPSHOT, "ProjectSnapshot");
    let doc = load_json(&examples_dir().join("valid/project-empty.json"));
    assert_valid(&validator, &doc);

    let snap: ProjectSnapshot = serde_json::from_value(doc.clone()).expect("deserialize");
    assert_round_trips(&snap, &doc);
}

#[test]
fn operation_result_validates_and_round_trips() {
    let catalog = Catalog::load().expect("catalog");
    let validator = for_def(&catalog, schema_ids::OPERATION_RESULT, "OperationResult");

    let result = OperationResult {
        project_id: "proj_example".to_string(),
        op_id: "op_rename_1".to_string(),
        previous_revision: 0,
        revision: 1,
        persisted: true,
        replayed: false,
        results: vec![OperationItemResult {
            index: 0,
            op_type: "set_project_name".to_string(),
            object_ids: vec!["proj_example".to_string()],
        }],
        diagnostic_delta: DiagnosticDelta::empty(),
    };
    let value = serde_json::to_value(&result).expect("serialize");
    assert_valid(&validator, &value);
    assert_round_trips(&result, &value);
}

#[test]
fn lifecycle_types_validate() {
    let catalog = Catalog::load().expect("catalog");

    let history = HistoryResponse {
        project_id: "proj_example".to_string(),
        envelopes: vec![
            serde_json::from_value(load_json(
                &examples_dir().join("valid/operation-envelope.json"),
            ))
            .expect("envelope"),
        ],
    };
    let hv = serde_json::to_value(&history).expect("serialize");
    assert_valid(
        &for_def(&catalog, schema_ids::API_LIFECYCLE, "HistoryResponse"),
        &hv,
    );

    let lease = LeaseRequest {
        author: "agent:layout".to_string(),
    };
    let lr = serde_json::to_value(&lease).expect("serialize");
    assert_valid(
        &for_def(&catalog, schema_ids::API_LIFECYCLE, "LeaseRequest"),
        &lr,
    );

    let state = LeaseState {
        author: "agent:layout".to_string(),
        acquired_at: 1_700_000_000_000,
        expires_at: Some(1_700_000_060_000),
    };
    let ls = serde_json::to_value(&state).expect("serialize");
    assert_valid(
        &for_def(&catalog, schema_ids::API_LIFECYCLE, "LeaseState"),
        &ls,
    );

    let error = ErrorEnvelope {
        error: ErrorBody {
            code: "REVISION_CONFLICT".to_string(),
            message: "expected revision 0 but current revision is 1".to_string(),
            path: Some("/expected_revision".to_string()),
            current_revision: Some(1),
            diagnostics: Vec::new(),
        },
    };
    let ev = serde_json::to_value(&error).expect("serialize");
    assert_valid(
        &for_def(&catalog, schema_ids::API_LIFECYCLE, "ErrorEnvelope"),
        &ev,
    );
}

#[test]
fn canonical_bytes_are_stable() {
    let doc = json!({ "b": [1, 2, 3], "a": { "z": null, "y": "x" } });
    let once = canonicalize(&doc).expect("once");
    let twice = canonicalize(&doc).expect("twice");
    assert_eq!(once, twice);
}
