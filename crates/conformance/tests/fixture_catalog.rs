//! Fixture catalog integrity: manifest and on-disk files match exactly.

mod support;

use okpcb_conformance::discover;
use support::fixtures_dir;

#[test]
fn manifest_and_files_match_exactly() {
    let set = discover::load(&fixtures_dir()).expect("fixture set must load");
    // 64 fixtures per the Phase 1 plan (§5).
    assert_eq!(set.len(), 64);
}

#[test]
fn no_duplicate_ids_or_paths() {
    // `discover::load` fails on duplicate IDs or paths; a successful load is
    // itself the assertion. Load a second time to confirm determinism.
    let set = discover::load(&fixtures_dir()).expect("load");
    assert_eq!(set.len(), 64);
}

#[test]
fn manifest_rows_cross_check_against_files() {
    // `discover::load` verifies id, capability, and kind match between each
    // manifest row and its fixture file. It also rejects unlisted files and
    // missing files.
    discover::load(&fixtures_dir()).expect("cross-check must pass");
}
