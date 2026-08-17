//! Structured manufacturing-export errors.
//!
//! Codes are stable, schema-shaped identifiers (`FAB_*`) that the API layer maps
//! into `ChecksEnvelope.fab` diagnostics. No error carries host, path, locale,
//! or clock data.

use std::fmt;

/// A manufacturing-export failure with a stable code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FabError {
    pub code: &'static str,
    pub message: String,
}

impl FabError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn coordinate_range(what: &str) -> Self {
        Self::new(
            "FAB_COORDINATE_RANGE",
            format!("{what} coordinate cannot be represented in the export format"),
        )
    }

    pub fn unsupported_geometry(what: &str) -> Self {
        Self::new(
            "FAB_UNSUPPORTED_GEOMETRY",
            format!("unsupported geometry: {what}"),
        )
    }

    pub fn unsupported_text(what: &str) -> Self {
        Self::new(
            "FAB_UNSUPPORTED_TEXT",
            format!("unsupported text glyph: {what}"),
        )
    }

    pub fn profile_invalid(what: &str) -> Self {
        Self::new(
            "FAB_PROFILE_INVALID",
            format!("invalid export profile: {what}"),
        )
    }

    pub fn corruption(what: &str) -> Self {
        Self::new(
            "FAB_INTERNAL_CORRUPTION",
            format!("internal corruption: {what}"),
        )
    }
}

impl fmt::Display for FabError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for FabError {}
