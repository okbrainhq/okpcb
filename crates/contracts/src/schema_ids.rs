//! Canonical `$id` values for the frozen v1 schemas.
//!
//! These are the single source of truth for schema references in the Rust
//! implementation; they must match the `$id` declarations in `spec/v1/schemas`.

pub const COMMON: &str = "https://okpcb.dev/spec/v1/schemas/common.schema.json";
pub const LAYERS: &str = "https://okpcb.dev/spec/v1/schemas/layers.schema.json";
pub const GEOMETRY: &str = "https://okpcb.dev/spec/v1/schemas/geometry.schema.json";
pub const ASSETS: &str = "https://okpcb.dev/spec/v1/schemas/assets.schema.json";
pub const FOOTPRINT: &str = "https://okpcb.dev/spec/v1/schemas/footprint.schema.json";
pub const PACKAGE_BINDING: &str = "https://okpcb.dev/spec/v1/schemas/package-binding.schema.json";
pub const PART_TYPE: &str = "https://okpcb.dev/spec/v1/schemas/part-type.schema.json";
pub const CIRCUIT: &str = "https://okpcb.dev/spec/v1/schemas/circuit.schema.json";
pub const OPERATIONS: &str = "https://okpcb.dev/spec/v1/schemas/operations.schema.json";
pub const OPERATION_ENVELOPE: &str =
    "https://okpcb.dev/spec/v1/schemas/operation-envelope.schema.json";
pub const OPERATION_RESULT: &str = "https://okpcb.dev/spec/v1/schemas/operation-result.schema.json";
pub const CHECKS_ENVELOPE: &str = "https://okpcb.dev/spec/v1/schemas/checks-envelope.schema.json";
pub const READ_MODELS: &str = "https://okpcb.dev/spec/v1/schemas/read-models.schema.json";
pub const API_LIFECYCLE: &str = "https://okpcb.dev/spec/v1/schemas/api-lifecycle.schema.json";
pub const PROJECT_SNAPSHOT: &str = "https://okpcb.dev/spec/v1/schemas/project-snapshot.schema.json";
pub const RULES: &str = "https://okpcb.dev/spec/v1/schemas/rules.schema.json";
pub const COPPER: &str = "https://okpcb.dev/spec/v1/schemas/copper.schema.json";
pub const SPATIAL: &str = "https://okpcb.dev/spec/v1/schemas/spatial.schema.json";
pub const CLEARANCE: &str = "https://okpcb.dev/spec/v1/schemas/clearance.schema.json";
pub const CONNECTIVITY: &str = "https://okpcb.dev/spec/v1/schemas/connectivity.schema.json";
pub const RATSNEST: &str = "https://okpcb.dev/spec/v1/schemas/ratsnest.schema.json";
pub const CANDIDATE_CHECK: &str = "https://okpcb.dev/spec/v1/schemas/candidate-check.schema.json";
