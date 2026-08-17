//! Parser/archive resource ceilings (plan §11.2).
//!
//! Every counter is bounded so a malformed input can only produce a stable
//! diagnostic, never an allocation panic.

/// Maximum ZIP compressed bytes.
pub const ZIP_MAX_COMPRESSED: u64 = 64 * 1024 * 1024;
/// Maximum total uncompressed bytes across all members.
pub const ZIP_MAX_UNCOMPRESSED: u64 = 256 * 1024 * 1024;
/// Maximum number of ZIP members.
pub const ZIP_MAX_MEMBERS: usize = 32;
/// Maximum single member size.
pub const ZIP_MAX_MEMBER: u64 = 64 * 1024 * 1024;
/// Maximum member filename length.
pub const ZIP_MAX_NAME: usize = 200;

/// Maximum Gerber/Excellon commands/features per job.
pub const CAM_MAX_FEATURES: usize = 5_000_000;
/// Maximum apertures/tools.
pub const CAM_MAX_APERTURES: usize = 10_000;
/// Maximum vertices per macro primitive.
pub const CAM_MAX_MACRO_VERTICES: usize = 5_000;
/// Maximum region vertices per file.
pub const CAM_MAX_REGION_VERTICES: usize = 1_000_000;
/// Maximum attribute/token length.
pub const CAM_MAX_TOKEN: usize = 4_096;

/// Maximum CSV bytes each.
pub const CSV_MAX_BYTES: usize = 16 * 1024 * 1024;
/// Maximum CSV records.
pub const CSV_MAX_RECORDS: usize = 100_000;
/// Maximum CSV fields.
pub const CSV_MAX_FIELDS: usize = 64;
/// Maximum bytes per CSV field.
pub const CSV_MAX_FIELD: usize = 4_096;
