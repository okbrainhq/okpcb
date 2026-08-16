-- Phase 2 initial schema: projects, append-only operation log, idempotency
-- keys, materialized snapshots, immutable asset storage, and project leases.
-- JSON is stored as canonical UTF-8 bytes in BLOB columns; hashes are raw
-- 32-byte SHA-256 values.

CREATE TABLE IF NOT EXISTS schema_migrations (
    version         INTEGER PRIMARY KEY,
    name            TEXT NOT NULL,
    applied_at_ms   INTEGER NOT NULL CHECK (applied_at_ms >= 0)
) STRICT;

CREATE TABLE projects (
    project_id          TEXT PRIMARY KEY NOT NULL,
    schema_version      INTEGER NOT NULL CHECK (schema_version = 2),
    current_revision    INTEGER NOT NULL
        CHECK (current_revision BETWEEN 0 AND 9007199254740991),
    created_at_ms       INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms       INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

CREATE TABLE ops_log (
    project_id              TEXT NOT NULL,
    revision                INTEGER NOT NULL
        CHECK (revision BETWEEN 1 AND 9007199254740991),
    op_id                   TEXT NOT NULL,
    author                  TEXT NOT NULL,
    expected_revision       INTEGER NOT NULL
        CHECK (expected_revision BETWEEN 0 AND 9007199254740991),
    strict_drc              INTEGER NOT NULL CHECK (strict_drc IN (0, 1)),
    envelope_json           BLOB NOT NULL CHECK (length(envelope_json) > 0),
    envelope_sha256         BLOB NOT NULL CHECK (length(envelope_sha256) = 32),
    result_json             BLOB NOT NULL CHECK (length(result_json) > 0),
    result_sha256           BLOB NOT NULL CHECK (length(result_sha256) = 32),
    snapshot_sha256_after   BLOB NOT NULL CHECK (length(snapshot_sha256_after) = 32),
    committed_at_ms         INTEGER NOT NULL CHECK (committed_at_ms >= 0),

    PRIMARY KEY (project_id, revision),
    UNIQUE (project_id, op_id),
    CHECK (expected_revision = revision - 1),

    FOREIGN KEY (project_id)
        REFERENCES projects(project_id)
        ON UPDATE RESTRICT
        ON DELETE RESTRICT
) STRICT;

CREATE TABLE idempotency_keys (
    project_id          TEXT NOT NULL,
    op_id               TEXT NOT NULL,
    request_sha256      BLOB NOT NULL CHECK (length(request_sha256) = 32),
    created_at_ms       INTEGER NOT NULL CHECK (created_at_ms >= 0),

    PRIMARY KEY (project_id, op_id),

    FOREIGN KEY (project_id, op_id)
        REFERENCES ops_log(project_id, op_id)
        ON UPDATE RESTRICT
        ON DELETE RESTRICT
) STRICT;

CREATE TABLE snapshots (
    project_id          TEXT NOT NULL,
    revision            INTEGER NOT NULL
        CHECK (revision BETWEEN 0 AND 9007199254740991),
    snapshot_json       BLOB NOT NULL CHECK (length(snapshot_json) > 0),
    snapshot_sha256     BLOB NOT NULL CHECK (length(snapshot_sha256) = 32),
    created_at_ms       INTEGER NOT NULL CHECK (created_at_ms >= 0),

    PRIMARY KEY (project_id, revision),

    FOREIGN KEY (project_id)
        REFERENCES projects(project_id)
        ON UPDATE RESTRICT
        ON DELETE RESTRICT
) STRICT;

CREATE TABLE assets (
    asset_kind          TEXT NOT NULL
        CHECK (asset_kind IN ('part_type', 'footprint')),
    asset_id            TEXT NOT NULL,
    asset_version       INTEGER NOT NULL
        CHECK (asset_version BETWEEN 1 AND 2147483647),
    declared_digest     TEXT NOT NULL
        CHECK (
            length(declared_digest) = 71
            AND substr(declared_digest, 1, 7) = 'sha256:'
        ),
    asset_json          BLOB NOT NULL CHECK (length(asset_json) > 0),
    canonical_sha256    BLOB NOT NULL CHECK (length(canonical_sha256) = 32),
    created_at_ms       INTEGER NOT NULL CHECK (created_at_ms >= 0),

    PRIMARY KEY (asset_kind, asset_id, asset_version)
) STRICT;

CREATE INDEX assets_by_digest
    ON assets(asset_kind, declared_digest);

CREATE TABLE leases (
    project_id          TEXT PRIMARY KEY NOT NULL,
    author              TEXT NOT NULL,
    acquired_at_ms      INTEGER NOT NULL CHECK (acquired_at_ms >= 0),
    renewed_at_ms       INTEGER NOT NULL CHECK (renewed_at_ms >= 0),
    expires_at_ms       INTEGER NOT NULL CHECK (expires_at_ms >= 0),

    FOREIGN KEY (project_id)
        REFERENCES projects(project_id)
        ON UPDATE RESTRICT
        ON DELETE RESTRICT
) STRICT;

CREATE INDEX leases_by_expiry
    ON leases(expires_at_ms);

CREATE TRIGGER ops_log_no_update
BEFORE UPDATE ON ops_log
BEGIN
    SELECT RAISE(ABORT, 'ops_log is append-only');
END;

CREATE TRIGGER ops_log_no_delete
BEFORE DELETE ON ops_log
BEGIN
    SELECT RAISE(ABORT, 'ops_log is append-only');
END;

CREATE TRIGGER idempotency_keys_no_update
BEFORE UPDATE ON idempotency_keys
BEGIN
    SELECT RAISE(ABORT, 'idempotency keys are immutable');
END;

CREATE TRIGGER idempotency_keys_no_delete
BEFORE DELETE ON idempotency_keys
BEGIN
    SELECT RAISE(ABORT, 'idempotency keys are immutable');
END;

CREATE TRIGGER assets_no_update
BEFORE UPDATE ON assets
BEGIN
    SELECT RAISE(ABORT, 'assets are immutable');
END;

CREATE TRIGGER assets_no_delete
BEFORE DELETE ON assets
BEGIN
    SELECT RAISE(ABORT, 'assets are immutable');
END;
