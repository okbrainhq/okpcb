//! Deterministic restore: materialize a project snapshot at a target revision
//! from the nearest stored snapshot plus the appended operation log.
//!
//! Restore verifies stored hashes and, for snapshots, schema validity. It does
//! **not** re-evaluate historical leases, idempotency, or strict-DRC decisions:
//! those were commit-time gates, not board state.

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use okpcb_contracts::validators::Validators;
use okpcb_contracts::wire::{OperationEnvelope, ProjectSnapshot};
use okpcb_core::reducer::reduce_batch;

use crate::assert_valid;
use crate::assets::load_catalog;
use crate::error::PersistenceError;
use crate::{canonical_bytes, sha256};

/// Materialize the snapshot at `target_revision` for `project_id`.
pub fn restore(
    conn: &Connection,
    project_id: &str,
    target_revision: u64,
    validators: &Validators,
) -> Result<ProjectSnapshot, PersistenceError> {
    // 1. Nearest snapshot at revision <= target.
    let snapshot_row: Option<(i64, Vec<u8>, Vec<u8>)> = conn
        .query_row(
            "SELECT revision, snapshot_json, snapshot_sha256 FROM snapshots
             WHERE project_id = ?1 AND revision <= ?2
             ORDER BY revision DESC LIMIT 1",
            params![project_id, target_revision as i64],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(PersistenceError::internal)?;

    let (base_revision, mut current) = match snapshot_row {
        Some((rev, json, hash)) => {
            if sha256(&json).as_slice() != hash.as_slice() {
                return Err(PersistenceError::Internal(
                    "snapshot hash mismatch (corruption)".to_string(),
                ));
            }
            let value: Value = serde_json::from_slice(&json).map_err(PersistenceError::internal)?;
            assert_valid(&validators.project_snapshot, &value)?;
            let snap: ProjectSnapshot =
                serde_json::from_value(value).map_err(PersistenceError::internal)?;
            if snap.revision != rev as u64 {
                return Err(PersistenceError::Internal(
                    "snapshot embedded revision mismatch".to_string(),
                ));
            }
            if snap.id != project_id {
                return Err(PersistenceError::Internal(
                    "snapshot project id mismatch".to_string(),
                ));
            }
            (rev as u64, snap)
        }
        None => {
            return Err(PersistenceError::Internal(
                "no snapshot found for project".to_string(),
            ));
        }
    };

    // 2. Replay appended operations S < revision <= H.
    let mut stmt = conn
        .prepare(
            "SELECT revision, envelope_json, envelope_sha256, result_json, result_sha256,
                    snapshot_sha256_after
             FROM ops_log
             WHERE project_id = ?1 AND revision > ?2 AND revision <= ?3
             ORDER BY revision ASC",
        )
        .map_err(PersistenceError::internal)?;

    let rows = stmt
        .query_map(
            params![project_id, base_revision as i64, target_revision as i64],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Vec<u8>>(1)?,
                    row.get::<_, Vec<u8>>(2)?,
                    row.get::<_, Vec<u8>>(3)?,
                    row.get::<_, Vec<u8>>(4)?,
                    row.get::<_, Vec<u8>>(5)?,
                ))
            },
        )
        .map_err(PersistenceError::internal)?;

    for row in rows {
        let (rev, env_json, env_hash, result_json, result_hash, snap_after_hash) =
            row.map_err(PersistenceError::internal)?;

        if sha256(&env_json).as_slice() != env_hash.as_slice() {
            return Err(PersistenceError::Internal(
                "envelope hash mismatch (corruption)".to_string(),
            ));
        }
        if sha256(&result_json).as_slice() != result_hash.as_slice() {
            return Err(PersistenceError::Internal(
                "result hash mismatch (corruption)".to_string(),
            ));
        }

        let env_value: Value =
            serde_json::from_slice(&env_json).map_err(PersistenceError::internal)?;
        assert_valid(&validators.operation_envelope, &env_value)?;
        let envelope: OperationEnvelope =
            serde_json::from_value(env_value).map_err(PersistenceError::internal)?;

        if rev as u64 != current.revision + 1 {
            return Err(PersistenceError::Internal(
                "operation log revision gap".to_string(),
            ));
        }
        if envelope.expected_revision != current.revision {
            return Err(PersistenceError::Internal(
                "operation expected_revision mismatch".to_string(),
            ));
        }

        let reduced = reduce_batch(
            &current,
            &envelope,
            &load_catalog(conn, &current, &envelope)?,
        )
        .map_err(|e| PersistenceError::Internal(e.to_string()))?;
        if reduced.revision != rev as u64 {
            return Err(PersistenceError::Internal(
                "reduced revision mismatch".to_string(),
            ));
        }

        let snap_value =
            serde_json::to_value(&reduced.snapshot).map_err(PersistenceError::internal)?;
        if sha256(&canonical_bytes(&snap_value)?).as_slice() != snap_after_hash.as_slice() {
            return Err(PersistenceError::Internal(
                "materialized snapshot hash mismatch (corruption)".to_string(),
            ));
        }

        current = reduced.snapshot;
    }

    if current.revision != target_revision {
        return Err(PersistenceError::Internal(
            "final revision mismatch".to_string(),
        ));
    }

    Ok(current)
}
