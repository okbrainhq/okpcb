//! Phase 2 wire-contract conformance (plan §7.6).
//!
//! Validates generated Phase 2 values against the frozen schemas and confirms
//! canonical byte stability and example round-trips. This adds no new v1
//! fixture capability: the v1 capability enum is frozen.

use std::path::{Path, PathBuf};

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::schema_ids;
use okpcb_contracts::validator::Validator;
use okpcb_contracts::wire::{
    DiagnosticDelta, ErrorBody, ErrorEnvelope, HistoryResponse, LeaseRequest, LeaseState,
    Operation, OperationEnvelope, OperationResult, ProjectSnapshot,
};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::empty_project;
use okpcb_core::reducer::reduce_batch;
use serde_json::Value;

fn catalog() -> Catalog {
    Catalog::load().expect("catalog")
}

fn def(catalog: &Catalog, id: &str, name: &str) -> Validator {
    Validator::for_def(catalog, id, name).expect("compile schema")
}

fn assert_valid(validator: &Validator, doc: &Value) {
    let issues = validator.validate(doc);
    assert!(issues.is_empty(), "must validate, got {issues:?}");
}

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/v1/examples")
}

fn load_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("read")).expect("parse")
}

fn canonical(snap: &ProjectSnapshot) -> String {
    canonicalize(&serde_json::to_value(snap).expect("serialize")).expect("canonicalize")
}

#[test]
fn generated_empty_snapshot_validates() {
    let catalog = catalog();
    let validator = def(&catalog, schema_ids::PROJECT_SNAPSHOT, "ProjectSnapshot");

    let snap = empty_project::new("proj_conformance", "Conformance");
    let value = serde_json::to_value(&snap).expect("serialize");
    assert_valid(&validator, &value);
    assert_eq!(value["revision"], 0);
    assert_eq!(value["schema_version"], 2);
}

#[test]
fn commit_and_dry_run_results_validate() {
    let catalog = catalog();
    let validator = def(&catalog, schema_ids::OPERATION_RESULT, "OperationResult");

    let base = empty_project::new("proj_conformance", "Start");
    let envelope = OperationEnvelope {
        op_id: "op_c".to_string(),
        author: "agent:c".to_string(),
        expected_revision: 0,
        strict_drc: true,
        operations: vec![Operation::SetProjectName {
            name: "Renamed".to_string(),
        }],
    };
    let reduced = reduce_batch(&base, &envelope, &AssetCatalog::new()).expect("reduce");

    let commit = OperationResult {
        project_id: "proj_conformance".to_string(),
        op_id: "op_c".to_string(),
        previous_revision: reduced.previous_revision,
        revision: reduced.revision,
        persisted: true,
        replayed: false,
        results: reduced.item_results.clone(),
        diagnostic_delta: DiagnosticDelta::empty(),
    };
    assert_valid(
        &validator,
        &serde_json::to_value(&commit).expect("serialize"),
    );

    let dry_run = OperationResult {
        persisted: false,
        ..commit.clone()
    };
    assert_valid(
        &validator,
        &serde_json::to_value(&dry_run).expect("serialize"),
    );
}

#[test]
fn structured_error_variants_validate() {
    let catalog = catalog();
    let validator = def(&catalog, schema_ids::API_LIFECYCLE, "ErrorEnvelope");

    let cases: &[(&str, Option<&str>, Option<u64>)] = &[
        ("NOT_FOUND", None, None),
        ("REVISION_CONFLICT", Some("/expected_revision"), Some(1)),
        ("OP_ID_CONFLICT", Some("/op_id"), None),
        ("LEASE_CONFLICT", Some("/author"), None),
        ("SCHEMA_INVALID", None, None),
        ("SEMANTIC_INVALID", Some("/operations/0/type"), None),
        ("INTERNAL", None, None),
    ];

    for (code, path, current_revision) in cases {
        let envelope = ErrorEnvelope {
            error: ErrorBody {
                code: (*code).to_string(),
                message: format!("message for {code}"),
                path: path.map(str::to_string),
                current_revision: *current_revision,
                diagnostics: Vec::new(),
            },
        };
        let value = serde_json::to_value(&envelope).expect("serialize");
        assert_valid(&validator, &value);
    }
}

#[test]
fn history_and_lease_responses_validate() {
    let catalog = catalog();

    let history = HistoryResponse {
        project_id: "proj_conformance".to_string(),
        envelopes: vec![],
    };
    let hv = serde_json::to_value(&history).expect("serialize");
    assert_valid(
        &def(&catalog, schema_ids::API_LIFECYCLE, "HistoryResponse"),
        &hv,
    );

    let request = LeaseRequest {
        author: "agent:a".to_string(),
    };
    let rv = serde_json::to_value(&request).expect("serialize");
    assert_valid(
        &def(&catalog, schema_ids::API_LIFECYCLE, "LeaseRequest"),
        &rv,
    );

    let state = LeaseState {
        author: "agent:a".to_string(),
        acquired_at: 1_000_000_000_000,
        expires_at: Some(1_000_000_060_000),
    };
    let sv = serde_json::to_value(&state).expect("serialize");
    assert_valid(&def(&catalog, schema_ids::API_LIFECYCLE, "LeaseState"), &sv);
}

#[test]
fn canonical_byte_stability() {
    let snap = empty_project::new("proj_conformance", "Stable");
    let once = canonical(&snap);
    let twice = canonical(&snap);
    assert_eq!(once, twice);
}

#[test]
fn operation_envelope_example_round_trips() {
    let catalog = catalog();
    let validator = def(
        &catalog,
        schema_ids::OPERATION_ENVELOPE,
        "OperationEnvelope",
    );

    let doc = load_json(&examples_dir().join("valid/operation-envelope.json"));
    assert_valid(&validator, &doc);

    let envelope: OperationEnvelope = serde_json::from_value(doc.clone()).expect("deserialize");
    let out = serde_json::to_value(&envelope).expect("serialize");
    assert_valid(&validator, &out);
    assert_eq!(
        canonicalize(&out).expect("canonical out"),
        canonicalize(&doc).expect("canonical in"),
        "round-trip must be byte-identical after canonicalization"
    );
}
