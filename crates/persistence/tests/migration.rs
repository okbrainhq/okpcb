//! Migration tests (plan §7.2).

mod common;

use std::path::PathBuf;

use okpcb_persistence::SqliteStore;
use okpcb_persistence::migrations::migrate;
use rusqlite::params;

#[test]
fn fresh_migration_and_idempotent_second_run() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("db.sqlite");
    let mut store = SqliteStore::open(&path).expect("open");

    migrate(store.conn_mut()).expect("first migrate");
    migrate(store.conn_mut()).expect("second migrate is a no-op");

    let count: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))
        .expect("count");
    assert_eq!(count, 1);
    drop(store);
    drop(dir);
}

#[test]
fn pragmas_and_strict_tables_are_active() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path: PathBuf = dir.path().join("db.sqlite");
    let mut store = SqliteStore::open(&path).expect("open");
    migrate(store.conn_mut()).expect("migrate");
    let conn = store.conn();

    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .expect("fk");
    assert_eq!(fk, 1, "foreign_keys must be ON");

    let journal: String = conn
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .expect("journal");
    assert_eq!(journal, "wal", "journal_mode must be WAL");

    let busy: i64 = conn
        .query_row("PRAGMA busy_timeout", [], |r| r.get(0))
        .expect("busy");
    assert_eq!(busy, 5000, "busy_timeout must be 5000");

    for table in [
        "projects",
        "ops_log",
        "idempotency_keys",
        "snapshots",
        "assets",
        "leases",
    ] {
        let sql: String = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1",
                params![table],
                |r| r.get(0),
            )
            .expect("table sql");
        assert!(
            sql.trim_end().ends_with("STRICT"),
            "table {table} must be STRICT: {sql}"
        );
    }
    drop(store);
    drop(dir);
}

#[test]
fn migration_creates_expected_tables() {
    let mut store = SqliteStore::open_in_memory().expect("open");
    migrate(store.conn_mut()).expect("migrate");
    let conn = store.conn();

    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .expect("prepare");
    let names: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .expect("query")
        .map(|r| r.expect("row"))
        .collect();

    for expected in [
        "schema_migrations",
        "projects",
        "ops_log",
        "idempotency_keys",
        "snapshots",
        "assets",
        "leases",
    ] {
        assert!(
            names.contains(&expected.to_string()),
            "missing table {expected}"
        );
    }
}
