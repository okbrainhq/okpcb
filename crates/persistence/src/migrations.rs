//! Migration runner.
//!
//! Migrations are applied in order inside individual transactions, and recorded
//! in `schema_migrations`. A second run is a no-op.

use std::collections::HashSet;

use rusqlite::{Connection, params};

use crate::error::PersistenceError;

/// The ordered migration list: `(version, name, sql)`.
pub const MIGRATIONS: &[(i64, &str, &str)] = &[
    (
        1,
        "0001_phase2",
        include_str!("../migrations/0001_phase2.sql"),
    ),
    (
        2,
        "0002_phase3",
        include_str!("../migrations/0002_phase3.sql"),
    ),
];

/// Apply any pending migrations. Idempotent.
pub fn migrate(conn: &mut Connection) -> Result<(), PersistenceError> {
    // The first migration creates this table, but we create it defensively so
    // that the applied-version check works even before any migration runs.
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version         INTEGER PRIMARY KEY,
            name            TEXT NOT NULL,
            applied_at_ms   INTEGER NOT NULL CHECK (applied_at_ms >= 0)
        ) STRICT;",
    )
    .map_err(PersistenceError::internal)?;

    let mut applied: HashSet<i64> = HashSet::new();
    {
        let mut stmt = conn
            .prepare("SELECT version FROM schema_migrations")
            .map_err(PersistenceError::internal)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, i64>(0))
            .map_err(PersistenceError::internal)?;
        for row in rows {
            applied.insert(row.map_err(PersistenceError::internal)?);
        }
    }

    for &(version, name, sql) in MIGRATIONS {
        if applied.contains(&version) {
            continue;
        }
        let tx = conn.transaction().map_err(PersistenceError::internal)?;
        tx.execute_batch(sql).map_err(PersistenceError::internal)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at_ms) VALUES (?1, ?2, 0)",
            params![version, name],
        )
        .map_err(PersistenceError::internal)?;
        tx.commit().map_err(PersistenceError::internal)?;
    }

    Ok(())
}
