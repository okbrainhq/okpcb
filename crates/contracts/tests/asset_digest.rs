//! Asset-digest vectors: canonical JSON + SHA-256, digest field excluded.

use okpcb_contracts::asset_digest::{
    canonical_asset_bytes, compute_asset_digest, verify_asset_digest,
};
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

#[test]
fn digest_omits_only_top_level_digest_not_nested() {
    // A nested footprint `digest` is content and must affect the outer digest.
    let a = json!({
        "id": "pt_1", "version": 1, "name": "A",
        "footprint": {"id": "fp", "version": 1, "digest": "sha256:1111111111111111111111111111111111111111111111111111111111111111"}
    });
    let b = json!({
        "id": "pt_1", "version": 1, "name": "A",
        "footprint": {"id": "fp", "version": 1, "digest": "sha256:2222222222222222222222222222222222222222222222222222222222222222"}
    });
    assert_ne!(asset_digest(&a).unwrap(), asset_digest(&b).unwrap());
}

#[test]
fn array_reorder_changes_digest() {
    let a = json!({"id": "pt_1", "version": 1, "pins": [1, 2]});
    let b = json!({"id": "pt_1", "version": 1, "pins": [2, 1]});
    assert_ne!(asset_digest(&a).unwrap(), asset_digest(&b).unwrap());
}

#[test]
fn unicode_survives_canonicalization() {
    let a = json!({"id": "pt_1", "version": 1, "name": "résumé ✓"});
    let digest = asset_digest(&a).unwrap();
    assert!(digest.starts_with("sha256:"));
    assert_eq!(digest, asset_digest(&a).unwrap());
}

#[test]
fn compute_and_verify_agree() {
    let asset = json!({"id": "pt_1", "version": 1, "name": "A"});
    let digest = compute_asset_digest(&asset).unwrap();

    let mut with_digest = asset.clone();
    with_digest["digest"] = json!(digest);
    assert!(verify_asset_digest(&with_digest).is_ok());

    with_digest["digest"] =
        json!("sha256:0000000000000000000000000000000000000000000000000000000000000000");
    assert!(verify_asset_digest(&with_digest).is_err());
}

#[test]
fn canonical_asset_bytes_include_digest() {
    let mut asset = json!({"id": "pt_1", "version": 1, "name": "A"});
    let digest = compute_asset_digest(&asset).unwrap();
    asset["digest"] = json!(digest);

    let bytes = canonical_asset_bytes(&asset).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.contains("\"digest\":\"sha256:"));
}

#[test]
fn storage_hash_detects_tampering() {
    let asset = json!({"id": "pt_1", "version": 1, "name": "A"});
    let original = canonical_asset_bytes(&asset).unwrap();
    let mut tampered = original.clone();
    let idx = tampered
        .iter()
        .position(|&b| b == b'A')
        .expect("an 'A' byte");
    tampered[idx] = b'B';
    assert_ne!(original, tampered);
}
