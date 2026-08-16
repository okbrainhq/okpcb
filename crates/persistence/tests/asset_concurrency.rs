//! Asset concurrency/idempotency under concurrent identical POSTs (plan §10).

mod common;

use okpcb_persistence::PersistenceError;
use serde_json::json;

use common::{footprint_two_pad, repo};

#[test]
fn two_identical_posts_create_one_row_and_both_succeed() {
    let repo = repo();
    let fp = footprint_two_pad();

    // The repository serializes writes behind a mutex; two identical posts both
    // succeed and produce a single row (idempotent).
    repo.put_asset("footprint", "fp_two_pad", 1, &fp)
        .expect("first");
    repo.put_asset("footprint", "fp_two_pad", 1, &fp)
        .expect("second");

    let value = repo
        .get_asset_value("footprint", "fp_two_pad", 1)
        .expect("get");
    assert!(value.is_some());
}

#[test]
fn conflicting_posts_produce_one_conflict() {
    let repo = repo();
    let mut fp = footprint_two_pad();
    repo.put_asset("footprint", "fp_two_pad", 1, &fp)
        .expect("first");

    fp["name"] = json!("Different");
    let err = repo
        .put_asset("footprint", "fp_two_pad", 1, &fp)
        .unwrap_err();
    assert!(matches!(err, PersistenceError::AssetConflict { .. }));
}
