//! The mutable project asset-reference head index (`project_asset_refs`).
//!
//! Replaced atomically inside the same transaction as each successful commit.
//! It is not operation history and is never embedded in snapshots.

use rusqlite::{Transaction, params};

use okpcb_contracts::wire::ProjectSnapshot;
use okpcb_core::assets::catalog::AssetCatalog;

use crate::error::PersistenceError;

/// Replace the `project_asset_refs` rows for `project_id` with the exact
/// part-type and footprint references pinned by `snapshot`.
pub fn sync_project_asset_refs(
    tx: &Transaction<'_>,
    project_id: &str,
    snapshot: &ProjectSnapshot,
    catalog: &AssetCatalog,
) -> Result<(), PersistenceError> {
    tx.execute(
        "DELETE FROM project_asset_refs WHERE project_id = ?1",
        params![project_id],
    )
    .map_err(PersistenceError::internal)?;

    for part in &snapshot.circuit.parts {
        // Part-type row.
        tx.execute(
            "INSERT INTO project_asset_refs
             (project_id, part_id, role, package_variant_id, asset_kind,
              asset_id, asset_version, asset_digest)
             VALUES (?1, ?2, 'part_type', ?3, 'part_type', ?4, ?5, ?6)",
            params![
                project_id,
                part.id,
                part.package_variant_id,
                part.part_type.id,
                part.part_type.version as i64,
                part.part_type.digest,
            ],
        )
        .map_err(PersistenceError::internal)?;

        // Footprint row, resolved transitively through the selected variant.
        if let Some(part_type) = catalog.resolve_part_type(&part.part_type)
            && let Some(variant) = part_type
                .package_variants
                .iter()
                .find(|v| v.id == part.package_variant_id)
        {
            tx.execute(
                "INSERT INTO project_asset_refs
                 (project_id, part_id, role, package_variant_id, asset_kind,
                  asset_id, asset_version, asset_digest)
                 VALUES (?1, ?2, 'footprint', ?3, 'footprint', ?4, ?5, ?6)",
                params![
                    project_id,
                    part.id,
                    part.package_variant_id,
                    variant.footprint.id,
                    variant.footprint.version as i64,
                    variant.footprint.digest,
                ],
            )
            .map_err(PersistenceError::internal)?;
        }
    }

    Ok(())
}
