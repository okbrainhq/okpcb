# Phase 2 Implementation Plan — Reducer, Persistence, and Project API

> **Read-only baseline finding:** the current checkout contains `DESIGN.md` and the untracked `docs/phase1-plan.md`, but not the Phase 1 `Cargo.toml`, `crates/`, `spec/v1/`, or fixtures described by that plan. Phase 2 must be implemented only after rebasing onto a Phase 1 commit that passes its full acceptance chain. DeepSeek must not reconstruct or alter frozen v1 contracts as part of Phase 2.

## 0. Scope and governing decisions

Phase 2 implements DESIGN.md §9 item 2 only:

- Deterministic reducer.
- Empty-project creation and materialized snapshots.
- SQLite operation log, idempotency records, snapshots, asset storage foundation, and project leases.
- Project lifecycle and operation HTTP endpoints.
- Revision, replay, history, optimistic concurrency, and ETag behavior.
- No circuit, placement, copper, DRC, rendering, immutable-asset HTTP endpoints, or exporters.

Normative order remains:

1. `DESIGN.md`.
2. `spec/v1/openapi.yaml`.
3. `spec/v1/schemas/*.schema.json`.
4. `spec/v1/semantics.md`.
5. Fixtures and examples.
6. Rust implementation.

If the concrete lifecycle fields below differ from the landed `api-lifecycle.schema.json`, **stop and reconcile the plan with the frozen schema; do not edit v1 to fit the implementation**.

---

## 1. Repository additions

### 1.1 Exact tree

The tree below is relative to the completed Phase 1 workspace. `new` means a new file; `modify` means extending an existing Phase 1 file.

```text
.
├── Cargo.toml                                      # modify: two workspace members/dependencies
├── Cargo.lock                                      # modify
├── .cargo/
│   └── config.toml                                 # modify: Phase 2 aliases only
├── .github/
│   └── workflows/
│       └── phase2.yml                              # new
│
├── crates/
│   ├── contracts/
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify: export wire types/hooks
│   │   │   └── wire/                              # new
│   │   │       ├── mod.rs
│   │   │       ├── common.rs
│   │   │       ├── project.rs
│   │   │       ├── operations.rs
│   │   │       ├── diagnostics.rs
│   │   │       └── lifecycle.rs
│   │   └── tests/
│   │       └── wire_schema_roundtrip.rs            # new
│   │
│   ├── core/
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify
│   │   │   ├── empty_project.rs                    # new
│   │   │   ├── operation_support.rs                # new
│   │   │   ├── reduce_error.rs                     # new
│   │   │   └── reducer.rs                          # new
│   │   └── tests/
│   │       ├── reducer_phase2.rs                    # new
│   │       └── reducer_determinism.rs               # new
│   │
│   ├── persistence/                                # new crate: okpcb-persistence
│   │   ├── Cargo.toml
│   │   ├── migrations/
│   │   │   └── 0001_phase2.sql
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── clock.rs
│   │   │   ├── error.rs
│   │   │   ├── migrations.rs
│   │   │   ├── repository.rs
│   │   │   ├── restore.rs
│   │   │   └── sqlite.rs
│   │   └── tests/
│   │       ├── migration.rs
│   │       ├── project_repository.rs
│   │       ├── idempotency.rs
│   │       ├── atomicity.rs
│   │       ├── leases.rs
│   │       ├── assets.rs
│   │       └── replay_determinism.rs
│   │
│   ├── api/                                        # new crate: okpcb-api
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── main.rs                             # binary: okpcb-server
│   │   │   ├── config.rs
│   │   │   ├── error.rs
│   │   │   ├── extract.rs
│   │   │   ├── response.rs                         # canonical JSON responses
│   │   │   ├── state.rs
│   │   │   └── handlers/
│   │   │       ├── mod.rs
│   │   │       ├── projects.rs
│   │   │       ├── operations.rs
│   │   │       ├── history.rs
│   │   │       └── leases.rs
│   │   └── tests/
│   │       ├── api_projects.rs
│   │       ├── api_operations.rs
│   │       ├── api_errors.rs
│   │       ├── api_leases.rs
│   │       └── support/
│   │           └── mod.rs
│   │
│   └── conformance/
│       └── tests/
│           └── phase2_wire_contracts.rs             # new
```

### 1.2 Why only two new crates

Do **not** add `crates/reducer`.

- `okpcb-core` is already the deterministic, I/O-free kernel. The reducer belongs there alongside units, layers, angles, and transforms.
- `okpcb-persistence` owns SQLite and transaction/replay behavior.
- `okpcb-api` owns Axum/Tokio, HTTP extraction, status mapping, and the server binary.
- A separate reducer crate would create another domain-type boundary without isolating an external dependency.
- A separate service crate is also unnecessary in Phase 2; the persistence repository may invoke the pure core reducer inside a SQLite transaction.

Dependency direction:

```text
okpcb-contracts
       ↑
   okpcb-core
       ↑
okpcb-persistence
       ↑
   okpcb-api

okpcb-conformance → contracts/core/api test adapters
```

No cycles are permitted.

### 1.3 Dependencies

Add through `[workspace.dependencies]`; exact versions come from the Phase 1 workspace policy and committed lockfile.

- `serde` with `derive`
- `serde_json`
- `thiserror`
- `sha2`
- `rusqlite` with `bundled`
- `axum`
- `tokio` with `macros`, `rt-multi-thread`, `net`, `signal`, `sync`, and `time`
- `tower` and `http-body-util` for router tests
- `ulid` for server-generated project IDs
- `tracing` and `tracing-subscriber`
- `tempfile` as a dev dependency

Do not add an ORM, async SQL abstraction, schema generator, code generator, or connection-pool dependency.

---

## 2. Phase 2 operation support

### 2.1 Supported now

Only one frozen v1 operation is executable in Phase 2:

| Type | Phase 2 behavior |
|---|---|
| `set_project_name` | Replace `snapshot.name` with the validated `name`; return the project ID in `object_ids` |

This single DRC-neutral operation is enough to prove:

- Ordered multi-operation batches.
- Atomic rollback.
- One-revision-per-batch behavior.
- Dry-run.
- Idempotency.
- History.
- Snapshot/replay determinism.
- Leases and optimistic concurrency.
- Compensating undo.

`POST /projects` is lifecycle behavior, not an operation-envelope operation.

### 2.2 Frozen operations recognized but rejected until later

The Serde operation enum must recognize every frozen v1 discriminator. The reducer returns `422 SEMANTIC_INVALID` at `/operations/{index}/type` for the following valid-but-not-yet-enabled types.

| Build phase | Deferred operations |
|---|---|
| Phase 3 — circuit/assets/ERC | `add_part`, `update_part`, `remove_part`, `migrate_part_asset`, `add_net`, `update_net`, `remove_net`, `set_no_connect`, `add_net_class`, `update_net_class`, `remove_net_class` |
| Phase 4 — board/placement | `set_outline`, `set_stackup`, `set_rules`, `place_part`, `move_part`, `rotate_part`, `flip_part`, `unplace_part` |
| Phase 5 — routing checks | `add_trace`, `update_trace`, `remove_trace`, `add_via`, `update_via`, `remove_via` |
| Phase 6 — planes/regions | `add_zone_intent`, `update_zone_intent`, `remove_zone_intent`, `add_region`, `update_region`, `remove_region` |
| Phase 7 — assembly/export data | `set_fab_part`, `set_fab_profile` |

Rules:

- Unknown operation discriminators fail schema validation as `SCHEMA_INVALID`.
- Known but deferred operations fail semantic validation as `SEMANTIC_INVALID`.
- A batch containing one deferred operation commits nothing, including preceding valid `set_project_name` items.
- No placeholder implementation may silently accept, ignore, or persist a deferred operation.

---

## 3. Operation-envelope semantics

### 3.1 `op_id` idempotency

Idempotency is scoped by `(project_id, op_id)`.

1. Validate and canonicalize the complete envelope.
2. Compute SHA-256 over RFC 8785 canonical envelope bytes.
3. Inside `BEGIN IMMEDIATE`, look up the idempotency key **before** revision and lease checks.
4. Outcomes:
   - No record: continue normally.
   - Same `op_id`, same hash: return the original result with `replayed: true`; do not increment revision or append history.
   - Same `op_id`, different hash: `409 OP_ID_CONFLICT`.
5. The hash includes `op_id`, `author`, `expected_revision`, `strict_drc`, every operation, and operation order.
6. Failed and dry-run requests never reserve an idempotency key.
7. Equivalent JSON with different whitespace or object-key order hashes identically.
8. The same `op_id` may be used in a different project.

First-commit result:

```json
{
  "persisted": true,
  "replayed": false
}
```

Exact retry:

```json
{
  "persisted": true,
  "replayed": true
}
```

All other result fields remain those of the original commit.

### 3.2 `expected_revision`

- New projects begin at revision `0`.
- Every successful committed batch advances exactly once to `previous_revision + 1`, regardless of operation count.
- A successful no-op-equivalent batch, such as setting the existing name with a new `op_id`, still advances revision.
- Failed batches, validations, and idempotent replays do not advance it.
- A stale value returns `409 REVISION_CONFLICT` with the current head revision.
- Revision overflow beyond `9_007_199_254_740_991` returns `422 SEMANTIC_INVALID`.
- `expected_revision` is the write precondition; `ETag` is initially read-only metadata. Do not invent `If-Match` behavior unless it is already in frozen OpenAPI.

### 3.3 Atomic batch

- Operations execute in array order against one private candidate snapshot.
- Preconditions are evaluated against the candidate state produced by preceding items.
- Only after all items, semantic validation, output-schema validation, and the strict-DRC gate succeed may SQLite records be written.
- The operation-log row, idempotency row, head revision update, and optional snapshot are one transaction.
- There is no partial item success response.

### 3.4 Strict DRC contract

Freeze this behavior now even though the DRC engine arrives later:

1. Compute deterministic diagnostic sets before and after the candidate batch.
2. `diagnostic_delta.added` contains post-state diagnostics absent by ID before.
3. `diagnostic_delta.removed` contains pre-state IDs absent afterward.
4. Both arrays are sorted by diagnostic ID.
5. `strict_drc: false` permits ordinary DRC errors and reports their delta.
6. `strict_drc: true` rejects only **new error-level DRC diagnostics**:
   - Existing DRC errors do not block a neutral or corrective operation.
   - Warnings never trigger strict rejection.
   - Rejection is `422 SEMANTIC_INVALID`.
   - Error path is `/strict_drc`.
   - `error.diagnostics` is the sorted set of newly introduced DRC errors.
   - Nothing is logged or persisted.

Phase 2 enables only `set_project_name`, which is statically classified as `DrcNeutral`. Its diagnostic delta is therefore empty, and either strict value is valid. **Do not implement a fake “all boards pass DRC” engine.** Enabling the first DRC-affecting operation must be compile/test-gated on a real deterministic evaluator.

### 3.5 Undo

There is no `undo` discriminator and no history rewrite.

Undo is a new ordinary compensating envelope:

```json
{
  "op_id": "op_restore_old_name",
  "author": "agent:editor",
  "expected_revision": 1,
  "strict_drc": false,
  "operations": [
    {
      "type": "set_project_name",
      "name": "Original name"
    }
  ]
}
```

This produces revision `2`; revision `1` remains in history. Future inverse operations must also obey current revision, lease, validation, and strict-DRC rules.

### 3.6 Conflict precedence

After raw request/schema validation and project lookup, commit checks occur in this exact order:

1. Existing `op_id`.
2. `expected_revision`.
3. Active lease.
4. Reducer support and semantic preconditions.
5. Candidate snapshot schema/invariants.
6. Strict-DRC gate.
7. Database writes.

This guarantees that an exact retry succeeds even if the project has since advanced or another author has acquired a lease.

`/ops/validate` performs revision, lease, reducer, schema, and strict-DRC checks, but neither reads nor writes idempotency state. Commit remains authoritative for duplicate-key behavior.

---

## 4. Reducer design

### 4.1 Pure signature

```rust
pub fn reduce_batch(
    base: &ProjectSnapshot,
    envelope: &OperationEnvelope,
) -> Result<ReducedBatch, ReduceError>;
```

```rust
pub struct ReducedBatch {
    pub snapshot: ProjectSnapshot,
    pub previous_revision: Revision,
    pub revision: Revision,
    pub item_results: Vec<OperationItemResult>,
}
```

The function:

- Performs no I/O.
- Reads no clock, database, environment variable, random generator, lease, or asset store.
- Mutates a clone, never `base`.
- Checks `expected_revision == base.revision`.
- Applies operations in order.
- Sets candidate revision only after every operation succeeds.
- Returns no persistence flags or timestamps.
- Does not decide idempotency or lease behavior.
- Does not execute DRC; the pre-commit diagnostic gate surrounds it.

### 4.2 `set_project_name`

For each item:

1. The contracts layer has already checked the frozen `Name` constraints.
2. Assign the exact validated string; do not silently trim or case-normalize.
3. Append:

```json
{
  "index": 0,
  "type": "set_project_name",
  "object_ids": ["proj_example"]
}
```

Multiple name changes in one batch produce one result per item; the final name is the last item’s value.

### 4.3 Empty snapshot construction

`empty_project::new(project_id, name)` must reproduce the landed `spec/v1/examples/valid/project-empty.json` exactly, substituting only:

- `id`
- `name`
- `revision: 0`

It must include:

- `schema_version: 2`
- Frozen coordinate-system constants.
- Empty circuit collections.
- Frozen empty outline/stackup representation.
- Empty placements and copper.
- `rules: null` where specified by the schema.
- Empty fab parts and the frozen profile.
- No timestamps, history, leases, diagnostics, or render state.

The Phase 1 plan has an ambiguity between an “empty stackup” and positive board thickness. The landed schema/example must resolve it; Phase 2 must not invent another representation.

### 4.4 Structural validation hooks

`okpcb-contracts` remains the sole JSON Schema authority.

Pipeline:

1. Parse raw JSON to `serde_json::Value`.
2. Validate against the exact frozen request schema.
3. Deserialize to the Serde wire type.
4. Invoke the core reducer for semantic behavior.
5. Serialize the candidate snapshot.
6. Validate candidate JSON against `project-snapshot.schema.json`.
7. Serialize and validate `OperationResult`.
8. Canonicalize before storage or HTTP response.

Malformed JSON, unknown fields, fractional integer tokens, invalid IDs, missing required fields, and invalid operation discriminators all become `422 SCHEMA_INVALID`.

Persistence restore also verifies hashes and validates stored snapshots/envelopes before deserializing them. Stored corruption is an internal server fault, never a client `422`.

### 4.5 Deterministic ordering

- Use `BTreeMap`, never `HashMap`, in observable output.
- ID-keyed arrays are lexicographically sorted by ID.
- Pin references use `(part_id, pin_number)` order.
- Diagnostic and object-reference arrays are sorted and deduplicated where required.
- Operation results preserve request array order.
- History is ascending by committed revision.
- Geometric sequence order remains untouched.
- HTTP JSON, database JSON, hashes, and test comparisons use the existing RFC 8785 canonicalizer.
- Random project IDs and storage timestamps exist outside reducer output.

### 4.6 ETag

`GET /api/v1/projects/:id` returns:

```http
ETag: "rev-42"
```

The quoted form is exact. The body revision and ETag revision must always agree.

---

## 5. SQLite persistence

### 5.1 Connection model

For Phase 2, use one `rusqlite::Connection` inside `Arc<std::sync::Mutex<SqliteStore>>`.

- Each Axum handler calls it through `tokio::task::spawn_blocking`.
- Never hold the mutex across an `.await`.
- This intentionally serializes local v1 database work and minimizes concurrency machinery.
- SQLite still protects against a second process through `BEGIN IMMEDIATE` and constraints.
- A pool may later replace this behind the repository API.

On every opened connection:

```sql
PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;
PRAGMA synchronous = FULL;
PRAGMA busy_timeout = 5000;
```

### 5.2 Exact initial DDL

`migrations/0001_phase2.sql`:

```sql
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
```

JSON is stored as canonical UTF-8 bytes in BLOB columns to prevent SQLite text coercion. Hashes are raw 32-byte SHA-256 values.

### 5.3 Project creation transaction

Inside `BEGIN IMMEDIATE`:

1. Generate `proj_` plus a lowercase ULID through an injected `ProjectIdGenerator`.
2. Construct the revision-0 empty snapshot.
3. Validate it against the frozen schema.
4. Canonicalize and hash it.
5. Insert `projects`.
6. Insert revision-0 `snapshots`.
7. Commit.

A generated-ID collision is retried with a bounded attempt count. Project creation does not create an operation-log or idempotency row.

### 5.4 Commit transaction

Inside one `BEGIN IMMEDIATE`:

1. Read project head; fail `NOT_FOUND` if absent.
2. Canonicalize/hash the envelope.
3. Resolve idempotency.
4. Compare `expected_revision`.
5. Read active lease at the injected current UTC instant.
6. Restore the head snapshot.
7. Invoke `reduce_batch`.
8. Validate the candidate snapshot and result.
9. Run the strict-DRC gate.
10. Canonicalize/hash envelope, result, and resulting snapshot.
11. Insert `ops_log`.
12. Insert `idempotency_keys`.
13. Insert a periodic snapshot if due.
14. Compare-and-set `projects.current_revision`.
15. Commit.

Any failure rolls back every row.

### 5.5 Snapshot strategy

- Persist the genesis snapshot at revision `0`.
- Persist a full snapshot every `100` committed revisions.
- Make the interval injectable in persistence tests; production constant remains `100`.
- Do not delete old snapshots or operations in Phase 2.
- Snapshot creation is in the same transaction as its corresponding operation.
- `snapshot_sha256_after` in every operation row records the expected materialized state even when no full snapshot is stored.

### 5.6 Restore algorithm

To restore revision `H`:

1. Start a consistent SQLite read transaction.
2. Read `projects.current_revision = H`.
3. Select the highest snapshot revision `S <= H`.
4. Verify snapshot hash, UTF-8, schema, project ID, and embedded revision.
5. Select operations `S < revision <= H` ordered ascending.
6. For every row:
   - Verify envelope/result hashes.
   - Require `row.revision == current.revision + 1`.
   - Require `envelope.expected_revision == current.revision`.
   - Apply only the pure state reducer.
   - Verify the materialized snapshot hash equals `snapshot_sha256_after`.
7. Require final embedded revision equals `H`.

Restore does **not** re-evaluate historical leases, idempotency, or strict-DRC decisions. Those were commit-time gates and are not board state.

### 5.7 Asset foundation

Implement internal `put_asset` and `get_asset` repository methods, but no HTTP endpoints.

- Same `(kind, id, version)` and identical canonical bytes: idempotent success.
- Same identity with different bytes or digest: persistence conflict.
- Digest validation uses `okpcb-contracts`.
- Updates and deletes are prohibited.
- No project asset-reference table is needed until Phase 3.

### 5.8 Clock

Provide:

```rust
pub trait Clock: Send + Sync {
    fn now_unix_ms(&self) -> i64;
}
```

- Production uses UTC Unix milliseconds.
- Tests use a manually advanced fake clock.
- Clock values never enter snapshots, reducers, or canonical operation results.
- Lease expiration uses `now >= expires_at` as expired.

---

## 6. Phase 2 API surface

Base URL:

```text
http://127.0.0.1:<port>/api/v1
```

Bind only to loopback in v1. All JSON bodies and errors use `application/json`.

### 6.1 Endpoint matrix

| Method | Path | Success |
|---|---|---|
| `POST` | `/projects` | `201 ProjectSnapshot` |
| `GET` | `/projects/:id` | `200 ProjectSnapshot`, `ETag` |
| `POST` | `/projects/:id/ops` | `200 OperationResult` |
| `POST` | `/projects/:id/ops/validate` | `200 OperationResult`, `persisted:false` |
| `GET` | `/projects/:id/history` | `200 HistoryResponse` |
| `POST` | `/projects/:id/lease` | `200 LeaseState` |
| `GET` | `/projects/:id/lease` | `200 LeaseState` or `204` when inactive |
| `DELETE` | `/projects/:id/lease` | `204` |

Do not add list-projects, health, asset, checks, read-model, render, or export routes in Phase 2.

### 6.2 Create project

Request:

```json
{
  "name": "Phase 2 project"
}
```

Response is the exact frozen `ProjectSnapshot` shape:

- Generated project ID.
- Revision `0`.
- Requested name.
- Exact frozen empty-project contents.

### 6.3 Get project

```http
GET /api/v1/projects/proj_example
Accept: application/json
```

```http
HTTP/1.1 200 OK
Content-Type: application/json
ETag: "rev-0"
```

Body is the materialized `ProjectSnapshot`. Unknown or invalid project IDs return `404 NOT_FOUND`.

### 6.4 Commit operations

Request:

```json
{
  "op_id": "op_rename_1",
  "author": "agent:phase2-smoke",
  "expected_revision": 0,
  "strict_drc": true,
  "operations": [
    {
      "type": "set_project_name",
      "name": "Renamed project"
    }
  ]
}
```

First response:

```json
{
  "project_id": "proj_example",
  "op_id": "op_rename_1",
  "previous_revision": 0,
  "revision": 1,
  "persisted": true,
  "replayed": false,
  "results": [
    {
      "index": 0,
      "type": "set_project_name",
      "object_ids": ["proj_example"]
    }
  ],
  "diagnostic_delta": {
    "added": [],
    "removed": []
  }
}
```

Exact retry changes only `replayed` to `true`.

### 6.5 Validate operations

The request is the same `OperationEnvelope`.

Response:

```json
{
  "project_id": "proj_example",
  "op_id": "op_validate_1",
  "previous_revision": 1,
  "revision": 2,
  "persisted": false,
  "replayed": false,
  "results": [
    {
      "index": 0,
      "type": "set_project_name",
      "object_ids": ["proj_example"]
    }
  ],
  "diagnostic_delta": {
    "added": [],
    "removed": []
  }
}
```

The candidate revision is reported, but project head, history, idempotency, and snapshots remain unchanged.

### 6.6 History

Phase 2 returns complete history in ascending revision order; no pagination is invented unless already frozen in OpenAPI.

```json
{
  "project_id": "proj_example",
  "revision": 1,
  "entries": [
    {
      "revision": 1,
      "envelope": {
        "op_id": "op_rename_1",
        "author": "agent:phase2-smoke",
        "expected_revision": 0,
        "strict_drc": true,
        "operations": [
          {
            "type": "set_project_name",
            "name": "Renamed project"
          }
        ]
      }
    }
  ]
}
```

History excludes:

- Dry-runs.
- Failed batches.
- Duplicate rows for idempotent replays.
- Leases and project-creation metadata.

### 6.7 Leases

Recommended binding to the frozen lifecycle contract:

Acquire or renew:

```json
{
  "author": "agent:layout",
  "ttl_seconds": 60
}
```

State:

```json
{
  "project_id": "proj_example",
  "author": "agent:layout",
  "expires_at": "2026-08-17T00:20:00.000Z"
}
```

Release:

```http
DELETE /api/v1/projects/proj_example/lease?author=agent%3Alayout
```

Semantics:

- No active lease: any author may mutate.
- Active lease and matching envelope `author`: mutation allowed.
- Active lease and different author: `409 LEASE_CONFLICT`.
- POST by the current author renews expiry to `now + ttl`.
- POST by another author conflicts.
- GET returns `204` if no active lease.
- DELETE by the current author returns `204`.
- DELETE with no active lease is idempotent `204`.
- DELETE by another author conflicts.
- Leases are cooperative labels, not authentication.
- A lease is checked once at transaction start; expiry during the transaction does not abort an already admitted batch.

Use the exact Phase 1 bounds if frozen. Otherwise the Phase 2 recommendation is integer `ttl_seconds` from `1` through `3600`.

### 6.8 Structured errors

Every body contains all frozen fields:

```json
{
  "error": {
    "code": "REVISION_CONFLICT",
    "message": "expected revision 0 but current revision is 1",
    "path": "/expected_revision",
    "current_revision": 1,
    "diagnostics": []
  }
}
```

| HTTP | Code | Concrete cases |
|---|---|---|
| `404` | `NOT_FOUND` | Unknown project route ID |
| `409` | `REVISION_CONFLICT` | Stale `expected_revision`; path `/expected_revision` |
| `409` | `OP_ID_CONFLICT` | Existing key with different canonical envelope; path `/op_id` |
| `409` | `LEASE_CONFLICT` | Different active lease author; path `/author` |
| `422` | `SCHEMA_INVALID` | Malformed JSON, unknown field, invalid ID/name, missing field, invalid type, empty/oversized operation array |
| `422` | `SEMANTIC_INVALID` | Deferred operation, revision overflow, reducer precondition failure, strict-DRC rejection |

Operation-internal missing references in future phases are `422 SEMANTIC_INVALID`, not project-level `404`.

Unexpected SQLite, corruption, or invariant failures must not be disguised as these client errors. Use the frozen OpenAPI internal-error response if one exists; absence of a declared 500 response is a contract-audit blocker.

### 6.9 Canonical HTTP output

Do not rely on Axum’s ordinary `Json<T>` key order. `response.rs` should:

1. Serialize to `serde_json::Value`.
2. Validate in tests and at persistence boundaries.
3. Canonicalize through `okpcb-contracts`.
4. Return canonical bytes with `Content-Type: application/json`.

---

## 7. Required tests

### 7.1 Core reducer

- Revision `0` empty snapshot validates against schema.
- One `set_project_name` changes only name and revision.
- Two name operations execute in order; last value wins.
- Item result indexes preserve request order.
- Base snapshot remains byte-identical after success.
- Base snapshot remains byte-identical after failure.
- Deferred operation yields `SEMANTIC_INVALID` at the exact item path.
- Valid item followed by deferred item rolls back the valid item.
- Stale revision fails.
- Revision overflow fails without panic.
- Setting the same name still produces a candidate revision increment.
- `strict_drc` true and false produce identical state for the DRC-neutral operation.
- Repeated reduction yields byte-identical canonical snapshots and item results.

### 7.2 Persistence

- Fresh migration succeeds and a second migration run is a no-op.
- Foreign keys, WAL, busy timeout, and strict tables are active.
- Project creation atomically writes project plus revision-0 snapshot.
- Successful commit atomically writes log, idempotency, head update, and due snapshot.
- Injected failure after each write point leaves no partial rows.
- Exact duplicate request returns replay and does not advance head.
- Canonically equivalent JSON retries successfully.
- Same `op_id` with changed author, revision, strict flag, operation, or order conflicts.
- Failed requests do not reserve `op_id`.
- Dry-run writes no table and does not reserve `op_id`.
- Stale revision writes nothing.
- Two concurrent requests at the same revision produce exactly one commit and one revision conflict.
- Two concurrent identical requests produce one commit and one replay.
- Exact replay succeeds even after another author acquires a lease.
- Snapshot interval behavior works with a test interval of `2`.
- Asset insert is idempotent for identical content and rejects mutation.
- Tampered snapshot, envelope, result, or state hash is detected as corruption.

### 7.3 Leases

- Acquire when absent.
- Renew by same author.
- Conflict by another author.
- Matching author operation succeeds.
- Different-author operation fails without writes.
- Expiry at exactly `now == expires_at`.
- Acquire by another author after expiry.
- Release by owner.
- Release when absent is idempotent.
- Release by non-owner conflicts.
- Lease state is excluded from snapshot and history.
- Lease survives process restart until its stored expiry.

### 7.4 API integration

Boot the real Axum router against a temporary SQLite file and validate every response against the frozen schema.

Required cases:

- Create returns `201`, revision `0`, and valid empty snapshot.
- GET returns exact ETag.
- Unknown project returns `404 NOT_FOUND`.
- Malformed JSON and unknown fields return `422 SCHEMA_INVALID`.
- Commit returns the exact `OperationResult`.
- Retry returns `replayed:true`.
- Stale revision returns current revision.
- Reused `op_id` with changed content returns `OP_ID_CONFLICT`.
- Deferred operation returns `SEMANTIC_INVALID`.
- Mixed valid/deferred batch remains atomic.
- Validate reports candidate revision but changes no state.
- History is ascending and contains one row per committed batch.
- Lease endpoint status and conflict behavior.
- All JSON is canonical and uses `application/json`.
- No unplanned route is registered.

### 7.5 Replay determinism test

`replay_from_genesis_matches_checkpointed_restore` must:

1. Use a fixed project ID and fake clock.
2. Commit at least `250` deterministic name batches.
3. Capture canonical head bytes and hash.
4. Close and reopen SQLite.
5. Restore from the revision-200 snapshot plus 50 log rows.
6. Compare bytes and hash.
7. In a copied test database, remove non-genesis snapshots through a test-only setup path.
8. Replay all 250 operations from revision `0`.
9. Compare canonical bytes, embedded revision, history, and head hash.

Run the test twice in the same process to catch ordering instability.

### 7.6 Conformance extension

Do not add a new v1 fixture capability: the Phase 1 capability enum does not reserve `reduce_operations`, and v1 is frozen.

Add `phase2_wire_contracts.rs` to:

- Validate generated empty snapshots against `project-snapshot.schema.json`.
- Validate commit and dry-run results.
- Validate each structured-error variant.
- Validate history and lease responses.
- Confirm canonical byte stability.
- Confirm the API operation example round-trips without unknown fields.

No changes to `spec/v1`, existing expected fixtures, or golden-board data are permitted.

---

## 8. Worker and reviewer execution order

### Stage 0 — Baseline gate

**DeepSeek V4 Pro**

1. Rebase onto completed Phase 1.
2. Run the Phase 1 command chain unchanged.
3. Inventory the exact lifecycle and error fields from frozen schemas.
4. Record any discrepancy with this plan before coding.

**Kimi K3**

- Confirm `spec/v1` is present and green.
- Confirm Phase 2 does not propose schema edits.
- Confirm the empty-stackup representation and lease/history fields.

### Stage 1 — Wire types and core reducer

**DeepSeek**

- Add Serde wire types that mirror frozen schemas.
- Add empty snapshot constructor.
- Add exhaustive operation enum and Phase 2 support matrix.
- Implement pure reducer and deterministic tests.

**Kimi**

- Verify no catch-all operation variant.
- Verify unknown vs deferred operation distinction.
- Verify no I/O or nondeterministic dependency in core.
- Verify every serialized test value validates against schemas.

### Stage 2 — SQLite persistence

**DeepSeek**

- Add migration, repository, clock, replay, hashing, idempotency, snapshot, lease, and asset foundation.
- Implement all transaction boundaries before API work.

**Kimi**

- Review transaction ordering and unique/FK constraints.
- Confirm no `INSERT OR REPLACE`.
- Confirm op log/idempotency/assets cannot be updated or deleted.
- Confirm replay ignores transient leases and historical DRC admission.

### Stage 3 — Axum API

**DeepSeek**

- Add custom request extraction and canonical response handling.
- Add only the Phase 2 routes.
- Use `spawn_blocking` for every database call.
- Bind to loopback by default and via validated configuration.

**Kimi**

- Compare router paths/statuses/headers/media types with OpenAPI.
- Verify no DB mutex is held over `.await`.
- Verify all domain failures have exact status/code/path mapping.
- Verify no hidden mutation path exists.

### Stage 4 — Integration, conformance, CI

**DeepSeek**

- Add concurrency, replay, restart, API, and contract tests.
- Add `phase2.yml`.
- Run the full acceptance chain.

**Kimi**

- Run the chain independently.
- Run replay/concurrency tests repeatedly.
- Confirm `git diff -- spec/v1 fixtures/v1 golden` is empty.
- Reject ignored/flaky tests or blessed-output changes.

---

## 9. Acceptance criteria

Phase 2 is complete only when:

1. Phase 1 remains fully green and frozen contracts are unchanged.
2. The workspace contains exactly two new production crates: persistence and API.
3. Core reduction is pure and deterministic.
4. Only `set_project_name` is enabled; every other v1 operation fails atomically.
5. New projects begin at revision `0` with a schema-valid canonical snapshot.
6. Every committed batch advances exactly one revision.
7. Idempotency survives server restart and canonical JSON formatting differences.
8. Same-key/different-content, stale revision, and lease conflicts return exact `409` codes.
9. Schema and semantic failures return exact `422` codes and JSON Pointers.
10. Dry-run uses the same reducer/lease/strict checks and writes nothing.
11. Operation log, result, state hash, idempotency, and snapshots are committed atomically.
12. Restore from snapshot plus log is byte-identical to replay from genesis.
13. History excludes failed, dry-run, and replay-only requests.
14. Leases are transient persistence state and never appear in project snapshots.
15. `GET /projects/:id` returns matching revision and quoted ETag.
16. All API responses validate against frozen schemas and serialize canonically.
17. No DRC, circuit, placement, copper, render, export, browser, auth, or KiCad functionality is introduced.
18. No files under `golden/` change.

---

## 10. Exact Cargo acceptance chain

From repository root:

```sh
rustup toolchain install 1.97.0 \
  --profile minimal \
  --component rustfmt,clippy

cargo fmt --all -- --check

cargo clippy \
  --locked \
  --workspace \
  --all-targets \
  --all-features \
  -- \
  -D warnings

cargo test \
  --locked \
  --workspace \
  --all-targets \
  --all-features

cargo test \
  --locked \
  --workspace \
  --doc

cargo test \
  --locked \
  -p okpcb-core \
  --test reducer_phase2

cargo test \
  --locked \
  -p okpcb-core \
  --test reducer_determinism

cargo test \
  --locked \
  -p okpcb-persistence

cargo test \
  --locked \
  -p okpcb-persistence \
  --test replay_determinism \
  replay_from_genesis_matches_checkpointed_restore

cargo test \
  --locked \
  -p okpcb-api

cargo test \
  --locked \
  -p okpcb-conformance \
  --test phase2_wire_contracts

cargo run \
  --locked \
  -p okpcb-conformance \
  -- validate \
  --fixtures fixtures/v1

cargo run \
  --locked \
  -p okpcb-conformance \
  -- self-test \
  --fixtures fixtures/v1

cargo run \
  --locked \
  -p okpcb-conformance \
  -- run \
  --target core \
  --fixtures fixtures/v1 \
  --require-capability normalize_angle \
  --require-capability transform_geometry \
  --require-capability resolve_layers
```

Run replay and concurrency tests a second time:

```sh
cargo test \
  --locked \
  -p okpcb-persistence \
  --test replay_determinism

cargo test \
  --locked \
  -p okpcb-persistence \
  --test idempotency

cargo test \
  --locked \
  -p okpcb-persistence \
  --test atomicity
```

---

## 11. Exact curl smoke chain

This assumes the lifecycle field names above match the frozen schema.

```sh
set -euo pipefail

RUN_DIR="$(mktemp -d)"
DB_PATH="${RUN_DIR}/okpcb.sqlite"
PORT=38127
BASE="http://127.0.0.1:${PORT}/api/v1"
SERVER_PID=""

cleanup() {
  if [ -n "${SERVER_PID}" ]; then
    kill "${SERVER_PID}" 2>/dev/null || true
    wait "${SERVER_PID}" 2>/dev/null || true
  fi
  rm -rf "${RUN_DIR}"
}
trap cleanup EXIT

cargo build \
  --locked \
  -p okpcb-api \
  --bin okpcb-server

start_server() {
  OKPCB_DB="${DB_PATH}" \
  OKPCB_BIND="127.0.0.1:${PORT}" \
    target/debug/okpcb-server \
    >"${RUN_DIR}/server.log" 2>&1 &
  SERVER_PID=$!

  for _ in $(seq 1 100); do
    STATUS="$(
      curl -sS \
        -o "${RUN_DIR}/ready.json" \
        -w '%{http_code}' \
        "${BASE}/projects/proj_missing" 2>/dev/null || true
    )"
    [ "${STATUS}" = "404" ] && return 0
    sleep 0.1
  done

  cat "${RUN_DIR}/server.log"
  return 1
}

start_server

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/create.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    -d '{"name":"Phase 2 smoke"}' \
    "${BASE}/projects"
)"
test "${STATUS}" = "201"

PROJECT_ID="$(
  python3 -c \
    'import json,sys; print(json.load(sys.stdin)["id"])' \
    <"${RUN_DIR}/create.json"
)"

python3 - "${RUN_DIR}/create.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 0
assert body["name"] == "Phase 2 smoke"
PY

curl -sS \
  -D "${RUN_DIR}/get.headers" \
  -o "${RUN_DIR}/get.json" \
  "${BASE}/projects/${PROJECT_ID}"

tr -d '\r' <"${RUN_DIR}/get.headers" |
  grep -Fx 'etag: "rev-0"' -i

cat >"${RUN_DIR}/op1.json" <<JSON
{
  "op_id": "op_smoke_1",
  "author": "curl:owner",
  "expected_revision": 0,
  "strict_drc": true,
  "operations": [
    {
      "type": "set_project_name",
      "name": "Committed name"
    }
  ]
}
JSON

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/commit.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/op1.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)"
test "${STATUS}" = "200"

python3 - "${RUN_DIR}/commit.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["previous_revision"] == 0
assert body["revision"] == 1
assert body["persisted"] is True
assert body["replayed"] is False
assert body["diagnostic_delta"] == {"added": [], "removed": []}
PY

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/replay.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/op1.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)"
test "${STATUS}" = "200"

python3 - "${RUN_DIR}/replay.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 1
assert body["persisted"] is True
assert body["replayed"] is True
PY

cat >"${RUN_DIR}/stale.json" <<JSON
{
  "op_id": "op_stale_1",
  "author": "curl:owner",
  "expected_revision": 0,
  "strict_drc": false,
  "operations": [
    {
      "type": "set_project_name",
      "name": "Must not commit"
    }
  ]
}
JSON

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/stale-response.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/stale.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)"
test "${STATUS}" = "409"

python3 - "${RUN_DIR}/stale-response.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["error"]["code"] == "REVISION_CONFLICT"
assert body["error"]["current_revision"] == 1
PY

cat >"${RUN_DIR}/validate.json" <<JSON
{
  "op_id": "op_validate_1",
  "author": "curl:owner",
  "expected_revision": 1,
  "strict_drc": false,
  "operations": [
    {
      "type": "set_project_name",
      "name": "Dry-run name"
    }
  ]
}
JSON

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/validate-response.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/validate.json" \
    "${BASE}/projects/${PROJECT_ID}/ops/validate"
)"
test "${STATUS}" = "200"

python3 - "${RUN_DIR}/validate-response.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["previous_revision"] == 1
assert body["revision"] == 2
assert body["persisted"] is False
assert body["replayed"] is False
PY

curl -sS \
  -X POST \
  -H 'Content-Type: application/json' \
  -d '{"author":"curl:owner","ttl_seconds":60}' \
  "${BASE}/projects/${PROJECT_ID}/lease" \
  >"${RUN_DIR}/lease.json"

cat >"${RUN_DIR}/foreign.json" <<JSON
{
  "op_id": "op_foreign_1",
  "author": "curl:other",
  "expected_revision": 1,
  "strict_drc": false,
  "operations": [
    {
      "type": "set_project_name",
      "name": "Must be lease-blocked"
    }
  ]
}
JSON

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/lease-conflict.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/foreign.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)"
test "${STATUS}" = "409"

python3 - "${RUN_DIR}/lease-conflict.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["error"]["code"] == "LEASE_CONFLICT"
PY

cat >"${RUN_DIR}/owner-op.json" <<JSON
{
  "op_id": "op_owner_2",
  "author": "curl:owner",
  "expected_revision": 1,
  "strict_drc": false,
  "operations": [
    {
      "type": "set_project_name",
      "name": "Lease-owned name"
    }
  ]
}
JSON

curl -sS \
  -X POST \
  -H 'Content-Type: application/json' \
  --data-binary "@${RUN_DIR}/owner-op.json" \
  "${BASE}/projects/${PROJECT_ID}/ops" \
  >"${RUN_DIR}/owner-response.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/history" \
  >"${RUN_DIR}/history.json"

python3 - "${RUN_DIR}/history.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 2
assert len(body["entries"]) == 2
assert [entry["revision"] for entry in body["entries"]] == [1, 2]
PY

STATUS="$(
  curl -sS \
    -o /dev/null \
    -w '%{http_code}' \
    -X DELETE \
    "${BASE}/projects/${PROJECT_ID}/lease?author=curl%3Aowner"
)"
test "${STATUS}" = "204"

kill "${SERVER_PID}"
wait "${SERVER_PID}" || true
SERVER_PID=""

start_server

curl -sS \
  -D "${RUN_DIR}/restart.headers" \
  -o "${RUN_DIR}/restart.json" \
  "${BASE}/projects/${PROJECT_ID}"

tr -d '\r' <"${RUN_DIR}/restart.headers" |
  grep -Fx 'etag: "rev-2"' -i

python3 - "${RUN_DIR}/restart.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 2
assert body["name"] == "Lease-owned name"
PY
```

---

## 12. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Current checkout lacks the claimed Phase 1 implementation | Hard baseline gate; Phase 2 starts only from a green Phase 1 commit |
| Lifecycle fields are under-specified in `phase1-plan.md` | Compare every shape with frozen `api-lifecycle.schema.json`; never silently change v1 |
| Rust DTOs drift from JSON Schema | Validate every request, generated snapshot, result, error, history, and lease test value against checked-in schemas |
| Async handlers block Tokio | Put every rusqlite operation in `spawn_blocking`; never hold a mutex over `.await` |
| Two writers both observe the same revision | `BEGIN IMMEDIATE`, revision comparison inside transaction, uniqueness constraints, and compare-and-set head update |
| Retry is rejected as stale after its original commit | Idempotency lookup precedes revision and lease checks |
| Canonically identical envelopes hash differently | Hash only RFC 8785 bytes from the shared contracts canonicalizer |
| Partial operation batches leak state | Reducer uses a private clone; DB records are one transaction |
| Snapshot masks reducer bugs | Persist per-operation resulting snapshot hash and test replay both with and without periodic snapshots |
| Reducer changes break old databases | Replay-determinism tests; v1 reducer behavior is immutable once operations are admitted |
| Strict DRC is faked before DRC exists | Enable only statically DRC-neutral `set_project_name`; reject all geometry/circuit operations |
| Wall-clock changes affect leases | Inject clock, cap TTL, persist UTC epoch milliseconds, and define `now >= expiry` exactly |
| Lease labels are mistaken for security | Document that v1 has no authentication; labels provide cooperative exclusion only |
| Asset table expands Phase 2 scope | Internal immutable put/get only; no asset HTTP routes or project asset operations |
| Unbounded history grows | Accept for local-only v1 if frozen API has no pagination; do not invent an incompatible query contract |
| Hash-map ordering leaks into JSON | Use ordered collections, explicit sorting, and canonical serialization |
| SQLite errors are misreported as client mistakes | Preserve internal errors; never map corruption or I/O failures to 404/409/422 |
| Scope drifts into later phases | Reviewer verifies the operation-support table, router table, dependencies, and zero diff under `spec/v1`, `fixtures/v1`, and `golden/` |

---

## 13. Planning note

This document is an implementation plan only. Creating it does not implement Phase 2 and does not authorize changes to the frozen v1 contracts.
