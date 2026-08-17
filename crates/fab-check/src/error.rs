//! Checker-owned errors and limits.

use std::fmt;

/// A structured checker failure with a stable code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckError {
    pub code: &'static str,
    pub message: String,
}

impl CheckError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn parse(what: impl Into<String>) -> Self {
        Self::new("FAB_CHECK_PARSE", what.into())
    }

    pub fn limit(what: impl Into<String>) -> Self {
        Self::new("FAB_CHECK_LIMIT", what.into())
    }

    pub fn malformed(what: impl Into<String>) -> Self {
        Self::new("FAB_CHECK_MALFORMED", what.into())
    }

    pub fn numeric(what: impl Into<String>) -> Self {
        Self::new("FAB_CHECK_NUMERIC_AMBIGUITY", what.into())
    }
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for CheckError {}
