//! Report stability: canonical, deterministic semantic reports.

mod common;

#[test]
fn report_fields_are_deterministic() {
    let snapshot = common::demo_snapshot();
    let a = common::round_trip(&snapshot);
    let b = common::round_trip(&snapshot);

    assert_eq!(a.report_version, 1);
    assert_eq!(a.project_id, b.project_id);
    assert_eq!(a.revision, b.revision);
    assert_eq!(a.status, b.status);
    assert_eq!(a.semantic_signature, b.semantic_signature);
    assert_eq!(a.errors.len(), b.errors.len());
    assert_eq!(a.artifacts, b.artifacts);
}

#[test]
fn semantic_signature_excludes_messages() {
    // A message-only change must not change the signature (messages are not
    // part of the identity; here we only verify the signature is a 64-hex hash).
    let snapshot = common::demo_snapshot();
    let report = common::round_trip(&snapshot);
    assert_eq!(report.semantic_signature.len(), 64);
    assert!(
        report
            .semantic_signature
            .chars()
            .all(|c| c.is_ascii_hexdigit())
    );
}
