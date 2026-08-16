//! Immutable-asset storage helpers and the exact asset-catalog loader.
//!
//! The catalog is built eagerly from the database before the reducer runs, so
//! the pure reducer/ERC/projection never performs I/O.

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use okpcb_contracts::wire::{AssetRef, Footprint, OperationEnvelope, PartType, ProjectSnapshot};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};

use crate::error::PersistenceError;
use crate::sha256;

/// A part-type reference plus the package variant selected by one part instance.
struct PartRef {
    part_type: AssetRef,
    package_variant_id: String,
}

fn collect_part_refs(
    base: &ProjectSnapshot,
    envelope: &OperationEnvelope,
) -> (Vec<PartRef>, Vec<PartRef>) {
    let mut base_refs = Vec::new();
    for part in &base.circuit.parts {
        base_refs.push(PartRef {
            part_type: part.part_type.clone(),
            package_variant_id: part.package_variant_id.clone(),
        });
    }

    let mut envelope_refs = Vec::new();
    for op in &envelope.operations {
        match op {
            okpcb_contracts::wire::Operation::AddPart { part } => {
                envelope_refs.push(PartRef {
                    part_type: part.part_type.clone(),
                    package_variant_id: part.package_variant_id.clone(),
                });
            }
            okpcb_contracts::wire::Operation::MigratePartAsset {
                part_type,
                package_variant_id,
                ..
            } => {
                envelope_refs.push(PartRef {
                    part_type: part_type.clone(),
                    package_variant_id: package_variant_id.clone(),
                });
            }
            _ => {}
        }
    }

    (base_refs, envelope_refs)
}

/// Read and verify a stored asset by exact `(kind, id, version, digest)`.
///
/// Returns `Ok(None)` when absent or when the stored digest does not match the
/// requested reference. Returns an internal error on hash corruption.
fn load_asset(
    conn: &Connection,
    kind: AssetKind,
    r: &AssetRef,
) -> Result<Option<Value>, PersistenceError> {
    let row: Option<(Vec<u8>, Vec<u8>, String)> = conn
        .query_row(
            "SELECT asset_json, canonical_sha256, declared_digest FROM assets
             WHERE asset_kind = ?1 AND asset_id = ?2 AND asset_version = ?3",
            params![kind.as_str(), r.id, r.version as i64],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(PersistenceError::internal)?;

    let Some((asset_json, canonical_sha256, declared_digest)) = row else {
        return Ok(None);
    };

    // Corruption detection: the stored canonical bytes must hash to the stored
    // raw digest.
    if sha256(&asset_json).as_slice() != canonical_sha256.as_slice() {
        return Err(PersistenceError::Internal(
            "asset canonical hash mismatch (corruption)".to_string(),
        ));
    }
    // The stored declared digest must match the requested exact reference.
    if declared_digest != r.digest {
        return Ok(None);
    }

    let value: Value = serde_json::from_slice(&asset_json).map_err(PersistenceError::internal)?;
    Ok(Some(value))
}

/// Load the exact asset catalog for a snapshot only (no envelope): every asset
/// pinned by the snapshot, strictly (a missing base asset is corruption).
pub fn load_snapshot_catalog(
    conn: &Connection,
    snapshot: &ProjectSnapshot,
) -> Result<AssetCatalog, PersistenceError> {
    let empty_envelope = OperationEnvelope {
        op_id: String::new(),
        author: String::new(),
        expected_revision: snapshot.revision,
        strict_drc: false,
        operations: Vec::new(),
    };
    load_catalog(conn, snapshot, &empty_envelope)
}

/// Load the exact asset catalog for a commit/replay: every asset pinned by the
/// base snapshot (strict — a missing base asset is corruption) plus every asset
/// mentioned by `add_part`/`migrate_part_asset` (lenient — a missing referenced
/// asset is reported by the reducer as `SEMANTIC_INVALID`).
pub fn load_catalog(
    conn: &Connection,
    base: &ProjectSnapshot,
    envelope: &OperationEnvelope,
) -> Result<AssetCatalog, PersistenceError> {
    let (base_refs, envelope_refs) = collect_part_refs(base, envelope);
    let mut catalog = AssetCatalog::new();

    let mut part_refs = Vec::with_capacity(base_refs.len() + envelope_refs.len());
    part_refs.extend(base_refs.into_iter().map(|r| (r, true)));
    part_refs.extend(envelope_refs.into_iter().map(|r| (r, false)));

    for (part_ref, strict) in part_refs {
        let part_type_value = load_asset(conn, AssetKind::PartType, &part_ref.part_type)?;
        let Some(part_type_value) = part_type_value else {
            if strict {
                return Err(PersistenceError::Internal(format!(
                    "base snapshot part type `{}@{}` is missing",
                    part_ref.part_type.id, part_ref.part_type.version
                )));
            }
            continue;
        };

        let part_type: PartType =
            serde_json::from_value(part_type_value.clone()).map_err(PersistenceError::internal)?;
        catalog.insert(
            AssetKind::PartType,
            &part_ref.part_type.id,
            part_ref.part_type.version,
            part_type_value,
        );

        // Transitively pin the selected package variant's footprint.
        if let Some(variant) = part_type
            .package_variants
            .iter()
            .find(|v| v.id == part_ref.package_variant_id)
        {
            let fp_value = load_asset(conn, AssetKind::Footprint, &variant.footprint)?;
            match fp_value {
                Some(value) => {
                    let footprint: Footprint = serde_json::from_value(value.clone())
                        .map_err(PersistenceError::internal)?;
                    catalog.insert(
                        AssetKind::Footprint,
                        &footprint.id,
                        footprint.version,
                        value,
                    );
                }
                None if strict => {
                    return Err(PersistenceError::Internal(format!(
                        "base snapshot footprint `{}@{}` is missing",
                        variant.footprint.id, variant.footprint.version
                    )));
                }
                None => {}
            }
        } else if strict {
            return Err(PersistenceError::Internal(format!(
                "base snapshot package variant `{}` is missing",
                part_ref.package_variant_id
            )));
        }
    }

    Ok(catalog)
}
