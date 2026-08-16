//! Pure circuit invariants shared by the reducer operations.

use std::collections::BTreeSet;

use okpcb_contracts::wire::circuit::NetClass;

/// Validate a reference designator against the frozen `Reference` shape
/// (defensive; the schema already enforces this on operation payloads).
pub fn reference_is_valid(reference: &str) -> bool {
    let bytes = reference.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    let first = bytes[0];
    if !first.is_ascii_alphabetic() {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || matches!(*b, b'.' | b'_' | b'-'))
}

/// Validate net-class dimensional invariants (via diameter strictly exceeds
/// drill; layer preferences are unique).
pub fn net_class_is_valid(net_class: &NetClass) -> bool {
    net_class.via_diameter_um > net_class.via_drill_um
        && net_class.layer_preference.len()
            == net_class
                .layer_preference
                .iter()
                .collect::<BTreeSet<_>>()
                .len()
}
