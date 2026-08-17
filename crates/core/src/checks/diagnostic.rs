//! Diagnostic construction and stable identity (plan §6.7).

use okpcb_contracts::asset_digest::sha256_hex;
use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::wire::{Diagnostic, Measurement};
use serde_json::json;

/// Sort object references ascending and remove duplicates.
pub fn sorted_unique(objects: &[String]) -> Vec<String> {
    let mut out: Vec<String> = objects.to_vec();
    out.sort();
    out.dedup();
    out
}

/// Sort measurements by `(name, unit, value)`.
pub fn sorted_measurements(measurements: &[Measurement]) -> Vec<Measurement> {
    let mut out: Vec<Measurement> = measurements.to_vec();
    out.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.unit.cmp(&b.unit))
            .then_with(|| a.value.cmp(&b.value))
    });
    out
}

/// The stable diagnostic id: `diag_` plus the lowercase SHA-256 of the RFC 8785
/// canonical identity object `{code, objects, location: null, measurements}`.
///
/// The human `message` is deliberately excluded so prose changes never churn
/// diagnostic ids.
pub fn diagnostic_id(code: &str, objects: &[String], measurements: &[Measurement]) -> String {
    let identity = identity_object(code, objects, measurements);
    let canonical = canonicalize(&identity).expect("diagnostic identity is canonicalizable");
    format!("diag_{}", sha256_hex(canonical.as_bytes()))
}

fn identity_object(
    code: &str,
    objects: &[String],
    measurements: &[Measurement],
) -> serde_json::Value {
    let objs = sorted_unique(objects);
    let ms = sorted_measurements(measurements);
    json!({
        "code": code,
        "objects": objs,
        "location": null,
        "measurements": ms.iter().map(|m| json!({
            "name": m.name,
            "value": m.value,
            "unit": m.unit
        })).collect::<Vec<_>>(),
    })
}

/// Build a complete diagnostic with sorted `objects`/`measurements` and a
/// stable id derived from the message-independent identity.
pub fn build_diagnostic(
    code: &str,
    objects: &[String],
    measurements: &[Measurement],
    message: String,
) -> Diagnostic {
    build_diagnostic_at(code, objects, measurements, None, message)
}

/// Build a diagnostic with an explicit board location.
pub fn build_diagnostic_at(
    code: &str,
    objects: &[String],
    measurements: &[Measurement],
    location: Option<okpcb_contracts::wire::DiagnosticLocation>,
    message: String,
) -> Diagnostic {
    let id = diagnostic_id(code, objects, measurements);
    Diagnostic {
        id,
        code: code.to_string(),
        objects: sorted_unique(objects),
        location,
        measurements: sorted_measurements(measurements),
        message,
    }
}

/// A measurement in the `count` unit.
pub fn count(name: &str, value: i64) -> Measurement {
    Measurement {
        name: name.to_string(),
        value,
        unit: "count".to_string(),
    }
}

/// A measurement in the `um` unit.
pub fn um(name: &str, value: i64) -> Measurement {
    Measurement {
        name: name.to_string(),
        value,
        unit: "um".to_string(),
    }
}
