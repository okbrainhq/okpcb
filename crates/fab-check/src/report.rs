//! Private `FabSemanticReportV1` (plan §13) and stable diagnostic identity.

use okpcb_contracts::asset_digest::sha256_hex;
use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::wire::{Diagnostic, DiagnosticLocation, Measurement};
use serde::Serialize;
use serde_json::json;

/// One ordered artifact record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArtifactRecord {
    pub name: String,
    pub byte_len: usize,
    pub sha256: String,
}

/// The private, versioned semantic report.
#[derive(Debug, Clone, Serialize)]
pub struct FabSemanticReportV1 {
    pub report_version: i64,
    pub project_id: String,
    pub revision: u64,
    pub profile: String,
    pub status: String,
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
    pub artifacts: Vec<ArtifactRecord>,
    pub semantic_signature: String,
}

impl FabSemanticReportV1 {
    pub fn new(project_id: String, revision: u64, profile: String) -> Self {
        Self {
            report_version: 1,
            project_id,
            revision,
            profile,
            status: "pass".to_string(),
            errors: Vec::new(),
            warnings: Vec::new(),
            artifacts: Vec::new(),
            semantic_signature: String::new(),
        }
    }

    /// Recompute `status` from errors/warnings and finalize the signature.
    pub fn finalize(&mut self) {
        self.status = if !self.errors.is_empty() {
            "fail"
        } else if !self.warnings.is_empty() {
            "warn"
        } else {
            "pass"
        }
        .to_string();

        let identity = json!({
            "errors": self.errors.iter().map(|d| &d.code).collect::<Vec<_>>(),
            "warnings": self.warnings.iter().map(|d| &d.code).collect::<Vec<_>>(),
            "artifacts": self.artifacts,
        });
        let canon = canonicalize(&identity).unwrap_or_default();
        self.semantic_signature = sha256_hex(canon.as_bytes());
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
}

fn sorted_measurements(mut ms: Vec<Measurement>) -> Vec<Measurement> {
    ms.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.value.cmp(&b.value)));
    ms
}

/// Build a diagnostic with a stable, message-independent id.
#[allow(clippy::cloned_ref_to_slice_refs)]
pub fn diagnostic(
    code: &str,
    objects: &[String],
    measurements: &[Measurement],
    message: String,
) -> Diagnostic {
    let mut objs = objects.to_vec();
    objs.sort();
    objs.dedup();
    let ms = sorted_measurements(measurements.to_vec());
    let identity = json!({
        "code": code,
        "objects": objs,
        "location": null,
        "measurements": ms.iter().map(|m| json!({"name": m.name, "value": m.value, "unit": m.unit})).collect::<Vec<_>>(),
    });
    let canon = canonicalize(&identity).unwrap_or_default();
    let id = format!("diag_{}", sha256_hex(canon.as_bytes()));
    Diagnostic {
        id,
        code: code.to_string(),
        objects: objs,
        location: None,
        measurements: ms,
        message,
    }
}

/// Build a diagnostic with a board location.
#[allow(dead_code)]
pub fn diagnostic_at(
    code: &str,
    objects: &[String],
    measurements: &[Measurement],
    location: DiagnosticLocation,
    message: String,
) -> Diagnostic {
    let mut d = diagnostic(code, objects, measurements, message);
    d.location = Some(location);
    d
}

/// A measurement helper in micrometres.
pub fn um(name: &str, value: i64) -> Measurement {
    Measurement {
        name: name.to_string(),
        value,
        unit: "um".to_string(),
    }
}
