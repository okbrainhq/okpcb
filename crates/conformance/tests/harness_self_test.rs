//! Harness self-test: the comparator is exact (no extra-field forgiveness, no
//! float-to-int coercion).

use okpcb_conformance::compare::compare;
use serde_json::json;

#[test]
fn comparator_detects_extra_actual_fields() {
    assert!(compare(&json!({"a": 1, "extra": 2}), &json!({"a": 1})).is_err());
}

#[test]
fn comparator_detects_missing_fields() {
    assert!(compare(&json!({"a": 1}), &json!({"a": 1, "b": 2})).is_err());
}

#[test]
fn comparator_does_not_coerce_fractional_coordinates() {
    // A JSON `1.0` is a distinct value from integer `1`; the comparator must
    // not coerce the fractional coordinate into an integer.
    assert!(compare(&json!({"x_um": 1.0}), &json!({"x_um": 1})).is_err());
}

#[test]
fn comparator_preserves_array_order() {
    assert!(compare(&json!([1, 2]), &json!([2, 1])).is_err());
}

#[test]
fn comparator_is_key_order_insensitive() {
    assert!(compare(&json!({"a": 1, "b": 2}), &json!({"b": 2, "a": 1})).is_ok());
}
