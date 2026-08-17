//! `okpcb-fab` — deterministic OKPCB manufacturing exporters.
//!
//! Produces BOM CSV, CPL CSV, Gerber RS-274X/X2, and Excellon 2 outputs from a
//! canonical [`FabExportInput`]. All output is reproducible: sorted, integer-only,
//! free of timestamps/randomness, and deterministically zipped.

pub mod archive;
pub mod csv;
pub mod decimal;
pub mod error;
pub mod excellon;
pub mod gerber;
pub mod manifest;
pub mod profile;
pub mod snapshot;

pub use archive::{ZipMember, build_zip, crc32};
pub use decimal::format_fixed;
pub use error::FabError;
pub use manifest::{ArtifactManifest, ManifestEntry};
pub use profile::JlcpcbV1;
pub use snapshot::{FabExportInput, build_export_input};

/// The complete, deterministic manufacturing bundle for one project revision.
#[derive(Debug, Clone, Default)]
pub struct FabBundle {
    pub bom: Vec<u8>,
    pub cpl: Vec<u8>,
    pub gerber_zip: Vec<u8>,
    pub manifest: ArtifactManifest,
}

/// Emit every manufacturing artifact from a canonical export input.
pub fn emit_all(input: &FabExportInput) -> Result<FabBundle, FabError> {
    let bom = csv::emit_bom(input)?;
    let cpl = csv::emit_cpl(input)?;
    let (gerber_zip, manifest) = gerber::emit_gerber_zip(input)?;
    Ok(FabBundle {
        bom,
        cpl,
        gerber_zip,
        manifest,
    })
}
