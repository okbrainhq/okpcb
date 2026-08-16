//! Exact JSON comparison for fixture results.
//!
//! The comparator canonicalizes object-key ordering only, then compares
//! integers, strings, nullability, array contents, and array order exactly.
//! Extra fields, missing fields, and fractional coordinates all fail.

use serde_json::Value;

/// Compare an actual result against an expected value.
///
/// Returns `Ok(())` on exact equality and `Err(description)` on the first
/// difference, including the JSON Pointer of the divergence.
pub fn compare(actual: &Value, expected: &Value) -> Result<(), String> {
    match diff(actual, expected, "") {
        None => Ok(()),
        Some(msg) => Err(msg),
    }
}

fn diff(actual: &Value, expected: &Value, path: &str) -> Option<String> {
    match (actual, expected) {
        (Value::Object(a), Value::Object(e)) => {
            // Extra fields in actual fail; missing fields in actual fail.
            for key in a.keys() {
                if !e.contains_key(key) {
                    return Some(format!("unexpected field at {path}/{key}"));
                }
            }
            for key in e.keys() {
                if !a.contains_key(key) {
                    return Some(format!("missing field at {path}/{key}"));
                }
            }
            for (key, ev) in e {
                if let Some(msg) = diff(&a[key], ev, &format!("{path}/{key}")) {
                    return Some(msg);
                }
            }
            None
        }
        (Value::Array(a), Value::Array(e)) => {
            if a.len() != e.len() {
                return Some(format!(
                    "array length mismatch at {path}: {} vs {}",
                    a.len(),
                    e.len()
                ));
            }
            for (i, (av, ev)) in a.iter().zip(e).enumerate() {
                if let Some(msg) = diff(av, ev, &format!("{path}/{i}")) {
                    return Some(msg);
                }
            }
            None
        }
        (Value::Number(a), Value::Number(e)) => {
            if a == e {
                None
            } else {
                // Distinguish integer/fractional mismatches explicitly.
                Some(format!("number mismatch at {path}: {a} != {e}"))
            }
        }
        (a, e) if a == e => None,
        (a, e) => Some(format!("value mismatch at {path}: {a} != {e}")),
    }
}

/// Strict integer/number equality used by the comparator. JSON `1` and `1.0`
/// are distinct values, so a fractional coordinate is never coerced to an
/// integer.
pub fn values_equal(actual: &Value, expected: &Value) -> bool {
    actual == expected
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn exact_equality_passes() {
        assert!(compare(&json!({"a": 1, "b": [1, 2]}), &json!({"b": [1, 2], "a": 1})).is_ok());
    }

    #[test]
    fn extra_field_fails() {
        let err = compare(&json!({"a": 1, "extra": 2}), &json!({"a": 1})).unwrap_err();
        assert!(err.contains("unexpected field"), "{err}");
    }

    #[test]
    fn missing_field_fails() {
        let err = compare(&json!({"a": 1}), &json!({"a": 1, "b": 2})).unwrap_err();
        assert!(err.contains("missing field"), "{err}");
    }

    #[test]
    fn fractional_is_not_integer() {
        assert!(!values_equal(&json!(1.0), &json!(1)));
        assert!(compare(&json!({"x_um": 1.0}), &json!({"x_um": 1})).is_err());
    }

    #[test]
    fn array_order_is_significant() {
        assert!(compare(&json!([1, 2]), &json!([2, 1])).is_err());
    }
}
