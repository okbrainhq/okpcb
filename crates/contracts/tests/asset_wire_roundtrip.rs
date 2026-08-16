//! Phase 3 asset wire-type round-trips against the frozen schemas.

use std::path::{Path, PathBuf};

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::schema_ids;
use okpcb_contracts::validator::Validator;
use okpcb_contracts::wire::{Footprint, PartType};
use serde_json::Value;

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/v1/examples")
}

fn load_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("read example")).expect("parse")
}

fn for_def(catalog: &Catalog, id: &str, def: &str) -> Validator {
    Validator::for_def(catalog, id, def).expect("compile")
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
fn part_type_example_round_trips() {
    let catalog = Catalog::load().expect("catalog");
    let validator = for_def(&catalog, schema_ids::PART_TYPE, "PartType");
    let doc = load_json(&examples_dir().join("valid/part-type.json"));
    assert!(validator.validate(&doc).is_empty());

    let pt: PartType = serde_json::from_value(doc.clone()).expect("deserialize");
    assert_round_trips(&pt, &doc);
}

#[test]
fn footprint_example_round_trips() {
    let catalog = Catalog::load().expect("catalog");
    let validator = for_def(&catalog, schema_ids::FOOTPRINT, "Footprint");
    let doc = load_json(&examples_dir().join("valid/footprint.json"));
    assert!(validator.validate(&doc).is_empty());

    let fp: Footprint = serde_json::from_value(doc.clone()).expect("deserialize");
    assert_round_trips(&fp, &doc);
}

#[test]
fn unknown_field_is_rejected_by_schema() {
    let catalog = Catalog::load().expect("catalog");
    let validator = for_def(&catalog, schema_ids::PART_TYPE, "PartType");
    let mut doc = load_json(&examples_dir().join("valid/part-type.json"));
    doc["bogus_field"] = serde_json::json!(42);
    assert!(!validator.validate(&doc).is_empty());
}
