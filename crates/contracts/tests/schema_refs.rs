//! Every `$ref` in every schema resolves offline through the catalog.

use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::validator::Validator;

#[test]
fn every_def_compiles_offline() {
    let catalog = Catalog::load().expect("catalog must load");
    let mut total = 0usize;
    for id in catalog.ids() {
        let schema = catalog.schema(id).unwrap();
        let defs = schema
            .get("$defs")
            .and_then(|d| d.as_object())
            .unwrap_or_else(|| panic!("schema {id} has no $defs"));
        for name in defs.keys() {
            Validator::for_def(&catalog, id, name)
                .unwrap_or_else(|e| panic!("failed to compile {id}#/$defs/{name}: {e}"));
            total += 1;
        }
    }
    // Sanity: the catalog carries a meaningful number of subschemas.
    assert!(total > 50, "expected many subschemas, got {total}");
}

#[test]
fn cross_document_refs_resolve() {
    let catalog = Catalog::load().expect("catalog must load");
    // ProjectSnapshot pulls in circuit, board, fab, layers, copper, rules, etc.
    let validator = Validator::for_def(
        &catalog,
        "https://okpcb.dev/spec/v1/schemas/project-snapshot.schema.json",
        "ProjectSnapshot",
    )
    .expect("project snapshot must compile offline");
    // A bare `{"id": "p"}` is missing all the cross-referenced sections.
    assert!(
        !validator
            .validate(&serde_json::json!({"id": "p"}))
            .is_empty()
    );
}
