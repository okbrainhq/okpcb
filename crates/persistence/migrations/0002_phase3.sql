-- Phase 3: exact asset references, immutable dependencies, and the mutable
-- project asset-reference head index.

CREATE UNIQUE INDEX assets_exact_reference
    ON assets(asset_kind, asset_id, asset_version, declared_digest);

CREATE TABLE asset_dependencies (
    asset_kind             TEXT NOT NULL CHECK (asset_kind = 'part_type'),
    asset_id               TEXT NOT NULL,
    asset_version          INTEGER NOT NULL
        CHECK (asset_version BETWEEN 1 AND 2147483647),
    asset_digest           TEXT NOT NULL,
    relation_kind          TEXT NOT NULL CHECK (relation_kind = 'package_footprint'),
    relation_id            TEXT NOT NULL,
    target_kind            TEXT NOT NULL CHECK (target_kind = 'footprint'),
    target_id              TEXT NOT NULL,
    target_version         INTEGER NOT NULL
        CHECK (target_version BETWEEN 1 AND 2147483647),
    target_digest          TEXT NOT NULL,

    PRIMARY KEY (
        asset_kind, asset_id, asset_version, relation_kind, relation_id
    ),

    FOREIGN KEY (asset_kind, asset_id, asset_version, asset_digest)
        REFERENCES assets(
            asset_kind, asset_id, asset_version, declared_digest
        )
        ON UPDATE RESTRICT
        ON DELETE RESTRICT,

    FOREIGN KEY (target_kind, target_id, target_version, target_digest)
        REFERENCES assets(
            asset_kind, asset_id, asset_version, declared_digest
        )
        ON UPDATE RESTRICT
        ON DELETE RESTRICT
) STRICT;

CREATE TABLE project_asset_refs (
    project_id             TEXT NOT NULL,
    part_id                TEXT NOT NULL,
    role                   TEXT NOT NULL
        CHECK (role IN ('part_type', 'footprint')),
    package_variant_id     TEXT NOT NULL,
    asset_kind             TEXT NOT NULL
        CHECK (asset_kind IN ('part_type', 'footprint')),
    asset_id               TEXT NOT NULL,
    asset_version          INTEGER NOT NULL
        CHECK (asset_version BETWEEN 1 AND 2147483647),
    asset_digest           TEXT NOT NULL,

    PRIMARY KEY (project_id, part_id, role),

    CHECK (
        (role = 'part_type' AND asset_kind = 'part_type')
        OR
        (role = 'footprint' AND asset_kind = 'footprint')
    ),

    FOREIGN KEY (project_id)
        REFERENCES projects(project_id)
        ON UPDATE RESTRICT
        ON DELETE RESTRICT,

    FOREIGN KEY (asset_kind, asset_id, asset_version, asset_digest)
        REFERENCES assets(
            asset_kind, asset_id, asset_version, declared_digest
        )
        ON UPDATE RESTRICT
        ON DELETE RESTRICT
) STRICT;

CREATE INDEX project_asset_refs_by_asset
    ON project_asset_refs(
        asset_kind, asset_id, asset_version, asset_digest
    );

CREATE TRIGGER asset_dependencies_no_update
BEFORE UPDATE ON asset_dependencies
BEGIN
    SELECT RAISE(ABORT, 'asset dependencies are immutable');
END;

CREATE TRIGGER asset_dependencies_no_delete
BEFORE DELETE ON asset_dependencies
BEGIN
    SELECT RAISE(ABORT, 'asset dependencies are immutable');
END;
