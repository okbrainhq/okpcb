//! Schema catalog metadata: unique `$id`s and metaschema conformance.

use std::collections::HashSet;

use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::validator::check_catalog;

#[test]
fn catalog_loads_with_unique_ids() {
    let catalog = Catalog::load().expect("catalog must load");
    // 25 v1 schemas per the plan.
    assert_eq!(catalog.ids().len(), 25);

    let mut seen = HashSet::new();
    for id in catalog.ids() {
        assert!(seen.insert(id.clone()), "duplicate $id: {id}");
        assert!(catalog.schema(id).is_some(), "missing schema for {id}");
        assert!(catalog.path(id).is_some(), "missing path for {id}");
    }
}

#[test]
fn every_schema_passes_its_declared_metaschema() {
    let catalog = Catalog::load().expect("catalog must load");
    check_catalog(&catalog).expect("every schema must pass its metaschema");
}

#[test]
fn every_id_matches_its_catalog_key() {
    let catalog = Catalog::load().expect("catalog must load");
    for id in catalog.ids() {
        let schema = catalog.schema(id).unwrap();
        let declared = schema.get("$id").and_then(|v| v.as_str()).unwrap();
        assert_eq!(declared, id, "$id/key mismatch for {id}");
    }
}
