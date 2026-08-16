//! Asset-digest vectors: canonical JSON + SHA-256, digest field excluded.

use okpcb_contracts::canonical_json::{asset_digest, canonicalize, is_integer_only};
use serde_json::json;

#[test]
fn canonical_json_sorts_keys() {
    let a = json!({"b": 2, "a": 1, "c": {"z": 26, "y": 25}});
    let canon = canonicalize(&a).unwrap();
    assert_eq!(canon, r#"{"a":1,"b":2,"c":{"y":25,"z":26}}"#);
}

#[test]
fn canonical_json_rejects_floats() {
    assert!(canonicalize(&json!({"x": 1.5})).is_err());
    assert!(canonicalize(&json!({"x": 1.0})).is_err());
    assert!(canonicalize(&json!([1, 2, 3])).is_ok());
}

#[test]
fn integer_only_invariant() {
    assert!(is_integer_only(
        &json!({"x": 1, "y": [2, 3], "z": {"w": 4}})
    ));
    assert!(!is_integer_only(&json!({"x": 1.5})));
}

#[test]
fn digest_is_deterministic_and_key_order_independent() {
    let a = json!({"id": "pt_1", "version": 1, "name": "A", "digest": "sha256:00"});
    let b = json!({"version": 1, "name": "A", "id": "pt_1", "digest": "sha256:00"});
    assert_eq!(asset_digest(&a).unwrap(), asset_digest(&b).unwrap());
}

#[test]
fn digest_excludes_top_level_digest_field() {
    let without = json!({"id": "pt_1", "version": 1, "name": "A"});
    let with_any = json!({"id": "pt_1", "version": 1, "name": "A", "digest": "sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"});
    assert_eq!(
        asset_digest(&without).unwrap(),
        asset_digest(&with_any).unwrap()
    );
}

#[test]
fn digest_changes_with_content() {
    let a = json!({"id": "pt_1", "version": 1, "name": "A"});
    let b = json!({"id": "pt_1", "version": 1, "name": "B"});
    assert_ne!(asset_digest(&a).unwrap(), asset_digest(&b).unwrap());
}

#[test]
fn digest_matches_known_vector() {
    // SHA-256 over the canonical JSON `{"id":"pt_v","version":1}` with `digest`
    // omitted. The vector is computed independently of this crate (sha256sum).
    let asset = json!({"version": 1, "id": "pt_v", "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000"});
    assert_eq!(
        asset_digest(&asset).unwrap(),
        "sha256:5216d85ddecf9f991f4cad678e29f8c755cccc891dec62ea470af5c07149563f"
    );
}
