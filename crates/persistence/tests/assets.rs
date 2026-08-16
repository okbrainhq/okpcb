//! Asset-foundation tests (plan §7.2, §5.7).

mod common;

use common::repo;
use okpcb_persistence::PersistenceError;
use serde_json::json;

#[test]
fn asset_insert_is_idempotent_for_identical_content() {
    let repo = repo();
    let asset = json!({ "id": "r_0805", "value": "10k" });

    repo.put_asset("part_type", "r_0805", 1, &asset)
        .expect("insert");
    repo.put_asset("part_type", "r_0805", 1, &asset)
        .expect("idempotent");
}

#[test]
fn asset_insert_rejects_mutation() {
    let repo = repo();
    let asset = json!({ "id": "r_0805", "value": "10k" });
    repo.put_asset("part_type", "r_0805", 1, &asset)
        .expect("insert");

    let mutated = json!({ "id": "r_0805", "value": "22k" });
    let err = repo
        .put_asset("part_type", "r_0805", 1, &mutated)
        .unwrap_err();
    assert!(
        matches!(err, PersistenceError::AssetConflict { .. }),
        "{err:?}"
    );
}

#[test]
fn asset_insert_rejects_unknown_kind() {
    let repo = repo();
    let err = repo
        .put_asset("unknown", "r_0805", 1, &json!({ "id": "r_0805" }))
        .unwrap_err();
    assert!(
        matches!(err, PersistenceError::AssetConflict { .. }),
        "{err:?}"
    );
}

#[test]
fn asset_get_returns_stored_content() {
    let repo = repo();
    let asset = json!({ "id": "r_0805", "value": "10k" });
    repo.put_asset("footprint", "fp_0805", 3, &asset)
        .expect("insert");

    let bytes = repo
        .get_asset("footprint", "fp_0805", 3)
        .expect("get")
        .expect("some");
    let value: serde_json::Value = serde_json::from_slice(&bytes).expect("parse");
    assert_eq!(value, asset);
}

#[test]
fn asset_versions_are_independent() {
    let repo = repo();
    repo.put_asset("part_type", "r_0805", 1, &json!({ "value": "10k" }))
        .expect("v1");
    repo.put_asset("part_type", "r_0805", 2, &json!({ "value": "22k" }))
        .expect("v2");

    assert!(
        repo.get_asset("part_type", "r_0805", 1)
            .expect("get")
            .is_some()
    );
    assert!(
        repo.get_asset("part_type", "r_0805", 2)
            .expect("get")
            .is_some()
    );
    assert!(
        repo.get_asset("part_type", "r_0805", 3)
            .expect("get")
            .is_none()
    );
}
