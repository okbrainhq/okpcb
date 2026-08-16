//! Phase 3 circuit wire-type round-trips against the frozen schemas.

use std::path::{Path, PathBuf};

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::schema_ids;
use okpcb_contracts::validator::Validator;
use okpcb_contracts::wire::{CircuitPart, Net, NetClass, ProjectSnapshot};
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
}

#[test]
fn populated_project_round_trips_typed_circuit_and_fab() {
    let catalog = Catalog::load().expect("catalog");
    let validator = for_def(&catalog, schema_ids::PROJECT_SNAPSHOT, "ProjectSnapshot");
    let doc = load_json(&examples_dir().join("valid/project-populated.json"));
    assert!(validator.validate(&doc).is_empty());

    let snap: ProjectSnapshot = serde_json::from_value(doc.clone()).expect("deserialize");
    assert_round_trips(&snap, &doc);

    // The typed circuit collections are populated.
    assert_eq!(snap.circuit.parts.len(), 1);
    assert_eq!(snap.circuit.nets.len(), 1);
    assert_eq!(snap.circuit.net_classes.len(), 1);
    assert_eq!(snap.fab.parts.len(), 1);
}

#[test]
fn circuit_member_types_round_trip_individually() {
    let catalog = Catalog::load().expect("catalog");
    let part_validator = for_def(&catalog, schema_ids::CIRCUIT, "CircuitPart");
    let net_validator = for_def(&catalog, schema_ids::CIRCUIT, "Net");
    let class_validator = for_def(&catalog, schema_ids::CIRCUIT, "NetClass");

    let part: CircuitPart = serde_json::from_value(serde_json::json!({
        "id": "part_u1", "reference": "U1", "value": "MCP6002",
        "part_type": {"id": "pt", "version": 1, "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000"},
        "package_variant_id": "soic8"
    }))
    .expect("part");
    let part_v = serde_json::to_value(&part).expect("serialize");
    assert!(part_validator.validate(&part_v).is_empty());

    let net: Net = serde_json::from_value(serde_json::json!({
        "id": "net_1", "name": "N1", "net_class_id": "audio",
        "pins": [{"part_id": "part_u1", "pin_number": "1"}]
    }))
    .expect("net");
    let net_v = serde_json::to_value(&net).expect("serialize");
    assert!(net_validator.validate(&net_v).is_empty());

    let class: NetClass = serde_json::from_value(serde_json::json!({
        "id": "audio", "track_width_um": 200, "clearance_um": 200,
        "via_diameter_um": 600, "via_drill_um": 300,
        "layer_preference": ["F.Cu", "B.Cu"]
    }))
    .expect("class");
    let class_v = serde_json::to_value(&class).expect("serialize");
    assert!(class_validator.validate(&class_v).is_empty());
}
