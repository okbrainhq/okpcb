//! Malformed-input rejection: ZIP and parser strictness.

use okpcb_fab::{ZipMember, build_zip};
use okpcb_fab_check::source::parse_zip;

#[test]
fn rejects_crc_mismatch() {
    let members = vec![ZipMember {
        name: "a.gtl".into(),
        bytes: b"hello".to_vec(),
    }];
    let mut zip = build_zip(&members).unwrap();
    // Corrupt a stored-data byte (after the 30-byte local header + 5-byte name).
    let data_off = 30 + 5;
    zip[data_off] ^= 0xFF;
    assert!(parse_zip(&zip).is_err());
}

#[test]
fn rejects_truncated_zip() {
    assert!(parse_zip(b"PK\x03\x04").is_err());
}

#[test]
fn rejects_path_traversal_member() {
    let members = vec![ZipMember {
        name: "a/b.gtl".into(),
        bytes: b"x".to_vec(),
    }];
    assert!(build_zip(&members).is_err());
}

#[test]
fn rejects_non_stored_compression() {
    // Build a valid zip, then flip the compression-method field of the first
    // local header (offset 8) to 8 (deflate).
    let members = vec![ZipMember {
        name: "a.gtl".into(),
        bytes: b"hello".to_vec(),
    }];
    let mut zip = build_zip(&members).unwrap();
    zip[8] = 8;
    assert!(parse_zip(&zip).is_err());
}
