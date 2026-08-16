//! Every fixture input and expected result validates offline.

mod support;

use okpcb_conformance::{discover, runner};
use okpcb_contracts::catalog::Catalog;
use support::fixtures_dir;

#[test]
fn all_fixtures_validate_offline() {
    let set = discover::load(&fixtures_dir()).expect("load");
    let catalog = Catalog::load().expect("catalog");
    runner::validate(&set, &catalog).expect("all fixtures must validate");
}

#[test]
fn conformance_schema_is_present() {
    let catalog = Catalog::load().expect("catalog");
    assert!(
        catalog
            .schema(runner::CONFORMANCE_FIXTURE_SCHEMA_ID)
            .is_some(),
        "conformance fixture schema must be in the catalog"
    );
}
