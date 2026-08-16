//! Canonical `$id` values for the frozen v1 schemas.
//!
//! These are the single source of truth for schema references in the Rust
//! implementation; they must match the `$id` declarations in `spec/v1/schemas`.

pub const COMMON: &str = "https://okpcb.dev/spec/v1/schemas/common.schema.json";
pub const OPERATIONS: &str = "https://okpcb.dev/spec/v1/schemas/operations.schema.json";
pub const OPERATION_ENVELOPE: &str =
    "https://okpcb.dev/spec/v1/schemas/operation-envelope.schema.json";
pub const OPERATION_RESULT: &str = "https://okpcb.dev/spec/v1/schemas/operation-result.schema.json";
pub const API_LIFECYCLE: &str = "https://okpcb.dev/spec/v1/schemas/api-lifecycle.schema.json";
pub const PROJECT_SNAPSHOT: &str = "https://okpcb.dev/spec/v1/schemas/project-snapshot.schema.json";
