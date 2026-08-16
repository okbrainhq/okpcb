# Phase 3 Implementation Plan — Circuit, Immutable Assets, ERC, and Wiring SVG

> **Read-only baseline finding:** the checkout inspected while planning was not a completed Phase 2 baseline. `crates/persistence`, `crates/api`, and `fixtures/` were absent; `spec/v1/schemas/` was partially present, while `spec/v1/openapi.yaml` and `spec/v1/semantics.md` were absent. This plan is therefore relative to the completed, green Phase 2 tree described in `docs/phase2-plan.md`. DeepSeek must not start Phase 3 until Phase 1 and Phase 2 are committed and pass their full acceptance chains.

Two contract issues require explicit Stage 0 review:

1. `docs/phase1-plan.md` says references are unique, while `DESIGN.md` §7.1 and this phase require duplicate references to be persistent ERC diagnostics. Because `DESIGN.md` is normative, this plan makes duplicate designators representable and non-blocking. If the landed `semantics.md` explicitly makes them blocking, stop and resolve the contradiction; do not silently edit frozen v1.
2. Frozen `conformance-fixture.schema.json` has no `erc` or `wiring_svg` capability. Phase 3 must use a separate non-normative Phase 3 suite while leaving `spec/v1` and `fixtures/v1` unchanged.

---

## 1. Scope

Phase 3 enables:

- Immutable footprint and part-type creation/read APIs.
- Embedded, immutable package bindings.
- Circuit part, net, no-connect, net-class, and asset-migration operations.
- Exact asset resolution during commit, dry-run, replay, and reads.
- Deterministic ERC and diagnostic deltas.
- `GET /projects/:id/parts`.
- `GET /projects/:id/nets`.
- `GET /projects/:id/checks`.
- `GET /projects/:id/render/wiring.svg`.
- Existing frozen `resolve_binding` conformance capability.
- A separate Phase 3 conformance suite for ERC and SVG.

Still deferred:

- Placement and footprint-to-board resolution.
- Board SVG/PNG.
- Copper operations, DRC, spatial indexing, physical connectivity, and ratsnest.
- Zone intents and regions.
- BOM/CPL/Gerber/Excellon.
- Browser editor.
- Separate package-binding resources or endpoints.
- Any KiCad or AI integration.

---

## 2. Exact Repository Additions

Relative to the completed Phase 2 workspace:

```text
.
├── Cargo.toml                                      # modify: projections member/dependencies
├── Cargo.lock                                      # modify
├── .cargo/
│   └── config.toml                                 # modify: Phase 3 aliases
├── .github/
│   └── workflows/
│       └── phase3.yml                              # new
│
├── crates/
│   ├── contracts/
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify
│   │   │   ├── canonical_json.rs                  # modify only if shared byte API is missing
│   │   │   ├── asset_digest.rs                    # new
│   │   │   └── wire/
│   │   │       ├── mod.rs                         # modify
│   │   │       ├── common.rs                      # modify: asset/pin/object helpers
│   │   │       ├── assets.rs                      # new
│   │   │       ├── circuit.rs                     # new
│   │   │       ├── operations.rs                  # modify: enable typed Phase 3 variants
│   │   │       ├── project.rs                     # modify: typed circuit/fab collections
│   │   │       ├── diagnostics.rs                 # modify: complete checks types
│   │   │       └── read_models.rs                 # new
│   │   └── tests/
│   │       ├── asset_digest.rs                    # extend existing Phase 1 vectors
│   │       ├── asset_wire_roundtrip.rs            # new
│   │       └── circuit_wire_roundtrip.rs          # new
│   │
│   ├── core/
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify
│   │   │   ├── reducer.rs                         # modify
│   │   │   ├── operation_support.rs               # modify
│   │   │   ├── reduce_error.rs                    # modify
│   │   │   ├── assets/
│   │   │   │   ├── mod.rs                        # new
│   │   │   │   ├── catalog.rs                    # new: pure in-memory exact assets
│   │   │   │   ├── validate.rs                   # new: asset semantic validation
│   │   │   │   └── binding.rs                    # new: pin/pad resolution
│   │   │   ├── circuit/
│   │   │   │   ├── mod.rs                        # new
│   │   │   │   ├── index.rs                      # new
│   │   │   │   ├── invariants.rs                 # new
│   │   │   │   └── operations.rs                 # new
│   │   │   └── checks/
│   │   │       ├── mod.rs                        # new
│   │   │       ├── diagnostic.rs                 # new
│   │   │       ├── erc.rs                        # new
│   │   │       └── envelope.rs                   # new
│   │   └── tests/
│   │       ├── asset_validation.rs               # new
│   │       ├── circuit_reducer_phase3.rs          # new
│   │       ├── circuit_batch_atomicity.rs         # new
│   │       ├── erc_phase3.rs                     # new
│   │       └── diagnostic_stability.rs            # new
│   │
│   ├── persistence/
│   │   ├── migrations/
│   │   │   └── 0002_phase3.sql                    # new
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify
│   │   │   ├── repository.rs                      # modify
│   │   │   ├── restore.rs                         # modify
│   │   │   ├── sqlite.rs                          # modify
│   │   │   ├── assets.rs                         # new
│   │   │   └── project_assets.rs                 # new
│   │   └── tests/
│   │       ├── assets_phase3.rs                   # new
│   │       ├── asset_concurrency.rs               # new
│   │       ├── project_asset_refs.rs              # new
│   │       └── phase3_replay.rs                   # new
│   │
│   ├── projections/                               # new crate: okpcb-projections
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   └── wiring/
│   │   │       ├── mod.rs
│   │   │       ├── model.rs
│   │   │       ├── layout.rs
│   │   │       ├── svg.rs
│   │   │       └── xml.rs
│   │   └── tests/
│   │       ├── wiring_svg.rs
│   │       └── wiring_determinism.rs
│   │
│   ├── api/
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify: routes
│   │   │   ├── state.rs                           # modify
│   │   │   ├── error.rs                           # modify
│   │   │   └── handlers/
│   │   │       ├── mod.rs                         # modify
│   │   │       ├── assets.rs                      # new
│   │   │       ├── circuit.rs                     # new
│   │   │       ├── checks.rs                      # new
│   │   │       └── render.rs                      # new
│   │   └── tests/
│   │       ├── api_assets.rs                      # new
│   │       ├── api_circuit.rs                     # new
│   │       ├── api_checks.rs                      # new
│   │       ├── api_wiring.rs                      # new
│   │       └── data/
│   │           └── phase3/
│   │               ├── footprint-two-pad-v1.json
│   │               ├── part-type-buffer-v1.json
│   │               └── part-type-buffer-v2.json
│   │
│   └── conformance/
│       ├── src/
│       │   ├── lib.rs                             # modify
│       │   ├── target.rs                          # modify: resolve_binding
│       │   ├── phase3/
│       │   │   ├── mod.rs                        # new
│       │   │   ├── case.rs                       # new
│       │   │   ├── discover.rs                   # new
│       │   │   ├── runner.rs                     # new
│       │   │   └── target.rs                     # new
│       │   └── bin/
│       │       └── okpcb-phase3-conformance.rs    # new
│       └── tests/
│           ├── phase3_conformance.rs              # new
│           ├── phase3_mutation_sentinels.rs       # new
│           └── support/
│               └── phase3_mutants.rs              # new
│
└── fixtures/
    ├── v1/                                         # unchanged
    └── phase3/
        ├── manifest.json
        ├── erc/
        │   ├── open-pin.case.json
        │   ├── single-pin-net.case.json
        │   ├── shorted-output.case.json
        │   ├── duplicate-reference.case.json
        │   ├── missing-pin-pad-map.case.json
        │   ├── power-input-undriven.case.json
        │   ├── power-output-conflict.case.json
        │   └── no-connect-ok.case.json
        └── wiring/
            ├── multi-unit.case.json
            └── multi-unit.expected.svg
```

No files under `spec/v1`, `fixtures/v1`, or `golden/` change in Phase 3.

### Dependency direction

```text
okpcb-contracts
       ↑
   okpcb-core
    ↑      ↑
persistence  projections
      \      /
       okpcb-api

okpcb-conformance → contracts/core/projections
```

Add only:

- `base64` for reversible, schema-safe pin/pad object-reference tokens.
- `roxmltree` as a test-only SVG parser.
- No Graphviz, layout engine, XML runtime, ORM, or template engine.

`okpcb-projections` is the only new production crate. Asset storage remains in the Phase 2 persistence crate.

---

## 3. Immutable Asset Model

### 3.1 Asset identities

Two independently addressable asset kinds exist:

- `part_type`
- `footprint`

A package binding is **embedded inside its owning part type**. It has a stable binding `id`, but no independent `version` or `digest`.

Consequences:

- There is no `/package-bindings` route.
- Changing pin types, units, package variants, or pin/pad mappings requires a new part-type version.
- Changing a footprint requires:
  1. Create a new footprint version.
  2. Create a new part-type version whose binding pins that footprint.
  3. Apply `migrate_part_asset`.

### 3.2 Digest computation

Use one implementation from `okpcb-contracts`:

```text
1. Parse and schema-validate the JSON object.
2. Clone the complete object.
3. Remove only the top-level "digest" property.
4. RFC 8785-canonicalize the remaining JSON.
5. SHA-256 the canonical UTF-8 bytes.
6. Format as "sha256:" plus 64 lowercase hexadecimal digits.
7. Compare with the submitted digest exactly.
```

Exact rules:

- Object keys use RFC 8785 ordering.
- Arrays retain submitted order; canonicalization does not sort arrays.
- Strings are not Unicode-normalized.
- Only the top-level `digest` is omitted.
- Nested footprint-reference digests remain included.
- Whitespace and input object-key order do not affect the digest.
- Integer lexical forms remain subject to frozen schema rules; floats and exponent forms are rejected.
- Store a second raw 32-byte SHA-256 over the complete canonical asset, including `digest`, for database-corruption detection.

Recommended API:

```rust
pub fn compute_asset_digest(asset: &serde_json::Value) -> Result<String, AssetDigestError>;
pub fn verify_asset_digest(asset: &serde_json::Value) -> Result<(), AssetDigestError>;
pub fn canonical_asset_bytes(asset: &serde_json::Value) -> Result<Vec<u8>, AssetDigestError>;
```

### 3.3 Version rules

- `id` and positive integer `version` are supplied by the client.
- The server does not allocate, increment, or infer versions.
- Versions need not be contiguous.
- There is no `latest` alias or fallback.
- `(kind, id, version)` is immutable.
- Same identity and same canonical complete content is an idempotent success.
- Same identity and different content is `409 ASSET_VERSION_CONFLICT`.
- Different IDs or versions are independent assets, even if logically similar.

### 3.4 Endpoint semantics

| Endpoint | Request | Success |
|---|---|---|
| `POST /api/v1/footprints` | Complete frozen `Footprint` body | `201`, canonical stored footprint |
| `GET /api/v1/footprints/:id/versions/:version` | No body | `200`, exact footprint |
| `POST /api/v1/part-types` | Complete frozen `PartType` body | `201`, canonical stored part type |
| `GET /api/v1/part-types/:id/versions/:version` | No body | `200`, exact part type |

Identical POST retry also returns `201` and the same canonical body; it creates no duplicate row.

Errors:

| Case | HTTP/code/path |
|---|---|
| Schema-invalid body | `422 SCHEMA_INVALID`, precise JSON Pointer |
| Declared digest mismatch | `422 SEMANTIC_INVALID`, `/digest` |
| Referenced footprint absent or digest mismatch | `422 SEMANTIC_INVALID`, `/package_variants/{i}/footprint` |
| Invalid binding | `422 SEMANTIC_INVALID`, exact binding/map path |
| Existing identity with different canonical content | `409 ASSET_VERSION_CONFLICT`, `/version` |
| Unknown exact GET | `404 NOT_FOUND` |

Asset endpoints do not use project revisions, project operation envelopes, or project leases.

### 3.5 Asset semantic validation

#### Footprint

Before storage, validate:

- Unique pad numbers.
- Unique graphic IDs.
- SMD: surface copper required, drill null.
- PTH: span copper and drill required; paste array empty.
- NPTH: copper null and drill required; paste array empty.
- Slot length is at least width.
- Layer-shape overrides are unique and refer to selected layers.
- `thermal` is non-null exactly when `zone_connect == "thermal"`.
- Expansion leaves a non-empty aperture.
- Polygon/courtyard rings satisfy the frozen local ring rules.
- IDs, angles, lengths, layers, and nullability match the frozen schemas.

This does not enable placed-footprint resolution; `resolve_footprint` remains Phase 4.

#### Part type and package binding

Validate:

- Pin numbers unique.
- Symbol-unit IDs unique.
- Unit pin lists contain no duplicates.
- Every pin occurs in exactly one symbol unit.
- Package-variant IDs unique.
- Every pinned footprint exists with exact `{id, version, digest}`.
- Every `pin_pad_map.pin_number` exists in the part type.
- Each pin occurs at most once in a binding map.
- Every mapped pad exists in the pinned footprint.
- A pad maps to at most one logical pin.
- Every mapped pad is electrically conductive; NPTH/mechanical pads remain unmapped.
- Pad-number equality with pin number is never inferred.
- Missing map entries are allowed so an incomplete package binding is representable and reported by ERC.

Post footprints before part types.

### 3.6 Project pinning

The frozen snapshot stores:

```json
{
  "id": "part_u1",
  "reference": "U1",
  "value": "MCP6002",
  "part_type": {
    "id": "pt_mcp6002",
    "version": 1,
    "digest": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  },
  "package_variant_id": "soic8"
}
```

The selected package variant contains the exact footprint `AssetRef`. Therefore:

- The snapshot directly pins the part type.
- The immutable part type transitively pins the footprint.
- `project_asset_refs` materializes both references as a persistence index, but does not add fields to the snapshot.

### 3.7 Phase 3 SQLite migration

`0002_phase3.sql`:

```sql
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
```

`project_asset_refs` is a mutable, derived head index. Replace its rows inside the same transaction as each successful commit. It is not operation history and is not embedded in snapshots.

---

## 4. Reducer and Asset Context

Extend the pure reducer:

```rust
pub fn reduce_batch(
    base: &ProjectSnapshot,
    envelope: &OperationEnvelope,
    assets: &AssetCatalog,
) -> Result<ReducedBatch, ReduceError>;
```

```rust
pub struct ReducedBatch {
    pub snapshot: ProjectSnapshot,
    pub previous_revision: Revision,
    pub revision: Revision,
    pub item_results: Vec<OperationItemResult>,
    pub changes: ChangeSet,
}
```

`AssetCatalog` is an immutable in-memory `BTreeMap`, populated by persistence before calling core. The reducer must never invoke SQLite or an abstract resolver that may perform I/O.

`ChangeSet` contains sorted sets of affected:

- Parts.
- Nets.
- Net classes.
- Pin references.
- Asset migrations.
- Project metadata.

It is the future incremental-check seam; Phase 3 still performs full ERC recomputation.

Commit pipeline:

1. Resolve Phase 2 idempotency/revision/lease precedence.
2. Restore base snapshot.
3. Load exact assets pinned by the base snapshot.
4. Load exact assets mentioned by `add_part` and `migrate_part_asset`.
5. Build `AssetCatalog`.
6. Full pre-state checks.
7. Reduce against a private snapshot clone.
8. Validate candidate snapshot and project asset closure.
9. Full post-state checks.
10. Compute diagnostic delta by diagnostic ID.
11. Apply strict-DRC gate to new **DRC errors only**.
12. Synchronize `project_asset_refs`.
13. Write log, idempotency, snapshot/head changes atomically.

ERC errors never cause `strict_drc: true` rejection.

---

## 5. Exact Phase 3 Operation Shapes

All operations remain inside the frozen Phase 2 envelope.

```json
{
  "op_id": "op_circuit_1",
  "author": "agent:circuit",
  "expected_revision": 0,
  "strict_drc": false,
  "operations": []
}
```

Exact operation shapes:

```json
[
  {
    "type": "add_part",
    "part": {
      "id": "part_u1",
      "reference": "U1",
      "value": "MCP6002",
      "part_type": {
        "id": "pt_mcp6002",
        "version": 1,
        "digest": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
      },
      "package_variant_id": "soic8"
    }
  },
  {
    "type": "update_part",
    "part_id": "part_u1",
    "reference": "U2",
    "value": "MCP6002-xSN"
  },
  {
    "type": "remove_part",
    "part_id": "part_u1"
  },
  {
    "type": "migrate_part_asset",
    "part_id": "part_u1",
    "part_type": {
      "id": "pt_mcp6002",
      "version": 2,
      "digest": "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    },
    "package_variant_id": "soic8_v2"
  },
  {
    "type": "add_net",
    "net": {
      "id": "net_audio",
      "name": "AUDIO",
      "net_class_id": "audio",
      "pins": [
        { "part_id": "part_u1", "pin_number": "1" },
        { "part_id": "part_r1", "pin_number": "2" }
      ]
    }
  },
  {
    "type": "update_net",
    "net": {
      "id": "net_audio",
      "name": "AUDIO_IN",
      "net_class_id": "audio",
      "pins": [
        { "part_id": "part_u1", "pin_number": "1" }
      ]
    }
  },
  {
    "type": "remove_net",
    "net_id": "net_audio"
  },
  {
    "type": "set_no_connect",
    "pin": {
      "part_id": "part_u1",
      "pin_number": "5"
    },
    "present": true
  },
  {
    "type": "add_net_class",
    "net_class": {
      "id": "audio",
      "track_width_um": 200,
      "clearance_um": 200,
      "via_diameter_um": 600,
      "via_drill_um": 300,
      "layer_preference": ["F.Cu", "B.Cu"]
    }
  },
  {
    "type": "update_net_class",
    "net_class": {
      "id": "audio",
      "track_width_um": 250,
      "clearance_um": 200,
      "via_diameter_um": 650,
      "via_drill_um": 300,
      "layer_preference": ["F.Cu", "B.Cu"]
    }
  },
  {
    "type": "remove_net_class",
    "net_class_id": "audio"
  }
]
```

### 5.1 Preconditions and effects

#### `add_part`

Preconditions:

- `part.id` is unused.
- Exact part type resolves by ID, version, and digest.
- Selected package variant exists.
- Selected footprint resolves exactly.
- Reference syntax is valid.
- Duplicate reference is allowed and becomes `ERC_DUPLICATE_REFERENCE`.
- Board placement with the same part ID does not already exist.

Effects:

- Add and sort circuit part by ID.
- Add exactly one default fab row:

```json
{
  "part_id": "part_u1",
  "lcsc_part": null,
  "dnp": false,
  "rotation_offset_mdeg": 0
}
```

- Result object IDs: `["part_u1"]`.
- Missing pin maps and open pins become diagnostics, not reducer failures.

#### `update_part`

Preconditions:

- Part exists.
- New reference/value validate.
- Asset and package selection are unchanged.

Effects:

- Replace only `reference` and `value`.
- Duplicate reference remains representable as ERC.
- Result: `[part_id]`.

#### `remove_part`

Preconditions:

- Part exists.
- It appears in no net endpoint.
- It appears in no no-connect.
- It has no placement.
- Future direct part-owned dependencies must already be removed.

Effects:

- Remove circuit part.
- Remove its required fab row as aggregate maintenance.
- Do not remove nets, no-connects, placement, or copper implicitly.
- Result: `[part_id]`.

#### `add_net`

Preconditions:

- Net ID unused.
- Net name unique and case-sensitive.
- Referenced net class exists.
- Endpoints are unique.
- Every part and logical pin exists.
- No endpoint belongs to another net.
- No endpoint is declared no-connect.
- Every endpoint resolves through the selected binding to at least one conductive pad.

Effects:

- Add and sort by net ID.
- Output/power conflicts are ERC, not blocking.
- Result: `[net_id]`.

#### `update_net`

Full replacement by the payload's existing ID.

Preconditions are those of `add_net`, evaluated after temporarily excluding the old version of that same net from endpoint-ownership checks.

Effects:

- Removed endpoints become undeclared opens unless another operation later in the batch adds a no-connect.
- Result: `[net_id]`.

#### `remove_net`

Preconditions:

- Net exists.
- No trace, via, zone intent, or region references it.

Effects:

- Remove only the net.
- Former endpoints become undeclared opens.
- Result: `[net_id]`.

#### `set_no_connect`

Preconditions:

- Part and pin exist.
- If `present: true`, the pin is not in a net.

Semantics:

- `true` when already present is an idempotent set.
- `false` when absent is an idempotent unset.
- A new envelope still advances one revision even if the set is state-equivalent.
- No-connect does not create a net or pad connection.
- Result: one encoded pin object reference.

#### Net-class CRUD

Add:

- ID unused.
- Via diameter strictly exceeds drill.
- Layer preferences are unique.

Update:

- ID exists.
- Complete replacement.
- Same dimensional invariants.

Remove:

- ID exists.
- No net references it.
- No cascade.

Net-class operations do not require a populated board stackup. Layer preference expresses circuit intent before board construction.

#### `migrate_part_asset`

Preconditions:

- Part exists.
- New exact part type, package variant, and footprint resolve.
- Every currently netted pin still exists in the new part type.
- Every currently netted pin resolves to at least one conductive pad in the new binding.
- Every current no-connect pin still exists.
- No net or no-connect endpoint is rewritten implicitly.

Effects:

- Replace only `part.part_type` and `package_variant_id`.
- Preserve part ID, reference, value, fab state, and any placement.
- New pins may introduce open/mapping ERC errors.
- Removed unused pins disappear.
- Existing copper is untouched; future physical connectivity/DRC recomputes from the new footprint.
- Cross-ID migrations are legal; migration is not restricted to a newer version of the same part-type ID.
- Result: `[part_id]`.

All failures point to `/operations/{index}/...` and roll back the whole batch.

---

## 6. ERC Engine

### 6.1 Exact v1 rules and stable codes

| Code | Severity | Trigger |
|---|---|---|
| `ERC_PIN_UNDECLARED_OPEN` | error | Logical pin is in no net and no no-connect |
| `ERC_NET_SINGLE_PIN` | error | Net has exactly one endpoint |
| `ERC_OUTPUT_OUTPUT_CONFLICT` | error | Net has at least two strong drivers and they are not all `power_out` |
| `ERC_POWER_OUTPUT_CONFLICT` | error | Net has at least two strong drivers and all are `power_out` |
| `ERC_POWER_INPUT_UNDRIVEN` | error | Net contains `power_in` pins but no `power_out` |
| `ERC_DUPLICATE_REFERENCE` | error | Two or more parts have exactly the same case-sensitive reference |
| `ERC_PIN_PAD_UNRESOLVED` | error | Instantiated logical pin has no mapping to a conductive pad |

Strong drivers are exactly:

- `output`
- `power_out`

These do not count as strong drivers in v1:

- `tri_state`
- `bidirectional`
- `open_collector`
- `open_emitter`
- `passive`
- `input`
- `power_in`
- `unspecified`

No generic “net has no output” diagnostic is added; analog/passive/external-source nets would otherwise produce false positives.

### 6.2 Open/no-connect behavior

- Every logical pin must be:
  - On one net, or
  - Explicitly listed in `no_connects`.
- A no-connect suppresses `ERC_PIN_UNDECLARED_OPEN`.
- A no-connect does not suppress `ERC_PIN_PAD_UNRESOLVED`; an instantiated package must still have a valid logical-to-physical binding for an ERC-clean result.
- A one-pin net is not equivalent to a no-connect.
- A pin cannot be both netted and no-connected; reducer preconditions block that state.

### 6.3 Power behavior

For every net:

- If `power_in_count > 0` and `power_out_count == 0`, emit one `ERC_POWER_INPUT_UNDRIVEN`.
- Two or more `power_out` pins emit one `ERC_POWER_OUTPUT_CONFLICT`.
- A mixture of `output` and `power_out` with at least two strong drivers emits one `ERC_OUTPUT_OUTPUT_CONFLICT`.
- A declared no-connect power pin does not participate in net-level power checks.

External supply connectors should declare their supplying pin as `power_out`; the kernel does not infer supply behavior from references or net names.

### 6.4 Duplicate references

- Comparison is exact and case-sensitive.
- `U1` and `u1` are different.
- Emit one group diagnostic per duplicated reference, not one diagnostic per pair.
- Sort involved part IDs.
- Part IDs remain unique and blocking.

### 6.5 Missing mappings

For every instantiated part and every declared logical pin:

1. Resolve selected package variant.
2. Find its `pin_pad_map` entry.
3. Resolve every listed pad in the exact footprint.
4. Count conductive pads.
5. Emit `ERC_PIN_PAD_UNRESOLVED` if the count is zero.

Invalid map references are blocked when creating the immutable part type. A valid but incomplete map remains representable and yields ERC.

### 6.6 Object references

`ObjectRef` cannot contain `+`, while `PinNumber` can. Use a reversible base64url token:

```text
pin object:
  {part_id}:pin:b64_{base64url_no_padding(pin_number UTF-8)}

pad object:
  {part_id}:pad:b64_{base64url_no_padding(pad_number UTF-8)}
```

Example:

```text
part_u1:pin:b64_MQ
```

`MQ` decodes to `"1"`. The maximum encoded reference remains below the frozen 192-character limit.

Net and part object references use their direct IDs.

### 6.7 Diagnostic structure and IDs

Circuit/ERC diagnostics have `location: null`; projected SVG coordinates must never become diagnostic locations.

Measurements are sorted by `name`. Examples:

| Diagnostic | Measurements |
|---|---|
| Single-pin net | `endpoint_count=1 count` |
| Output conflict | `driver_count=N count` |
| Power input undriven | `power_input_count=N`, `power_output_count=0` |
| Duplicate reference | `part_count=N count` |
| Missing mapping | `conductive_pad_count=0 count` |

Diagnostic ID:

```text
identity object =
{
  "code": CODE,
  "objects": SORTED_UNIQUE_OBJECT_REFS,
  "location": LOCATION_OR_NULL,
  "measurements": SORTED_MEASUREMENTS
}

id = "diag_" + lowercase_sha256(rfc8785(identity object))
```

Use the full 64-character digest. Human `message` is deliberately excluded so wording changes do not generate remove/add churn.

Ordering:

- `objects`: sorted and unique.
- `measurements`: sorted by `(name, unit, value)`.
- `errors` and `warnings`: sorted by diagnostic ID.
- Diagnostic delta:
  - `added`: complete post-state diagnostics absent by ID before.
  - `removed`: pre-state IDs absent afterward.
  - Both sorted by ID.

### 6.8 Recompute and incremental seam

Phase 3 implements:

```rust
pub fn evaluate_erc_full(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> ErcSection;

pub fn evaluate_erc(
    previous: Option<&ErcSection>,
    before: &ProjectSnapshot,
    after: &ProjectSnapshot,
    assets: &AssetCatalog,
    changes: &ChangeSet,
) -> ErcSection;
```

For Phase 3, `evaluate_erc` delegates to `evaluate_erc_full`. This is intentional, not fake incremental logic.

Every successful commit and dry-run evaluates pre- and post-state ERC. An idempotent replay returns its stored original result and does not create a new recomputation event.

Full recomputation remains permanently available as the verification oracle when a later incremental implementation is introduced.

### 6.9 Complete checks envelope during Phase 3

Because Phase 3 accepts no placement or copper operations:

- `placement`: pass, empty diagnostics.
- `drc`: pass, empty diagnostics.
- `route`:
  - `complete` only when there are no nets.
  - Otherwise `incomplete`.
  - `unrouted_nets`: every net ID.
  - For nets with at least two endpoints, `disconnected_components[net_id] = endpoint_count`.
  - `airwires = sum(max(endpoint_count - 1, 0))`.
  - `via_count = 0`.
  - `total_trace_um = 0`.
- `fab`:
  - `missing_lcsc`: sorted references of non-DNP parts with null LCSC.
  - `dnp_parts`: sorted DNP references.
  - `warn` if `missing_lcsc` is non-empty, otherwise `pass`.

This is valid for the Phase 3 admitted state space and must be replaced by physical check implementations as later operations become enabled.

---

## 7. Wiring SVG Projection

### 7.1 Pure interface

```rust
pub fn render_wiring_svg(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> Result<Vec<u8>, WiringRenderError>;
```

It performs no I/O, uses no clock/randomness, and returns UTF-8 SVG bytes.

The renderer consumes:

- Circuit parts.
- Exact part-type pins and symbol units.
- Nets.
- No-connects.
- Pin electrical types.

It does not consume:

- Footprint geometry.
- Board placements.
- Copper.
- Persistent schematic coordinates.

### 7.2 Canonical ordering

Before layout:

- Parts: `(reference, part_id)`.
- Units within a part: `unit_id`.
- Pins within a unit: `pin_number`.
- Nets: `net_id`.
- Net endpoints: `(part_id, pin_number)`.
- No-connects: `(part_id, pin_number)`.

Sorting is explicit and independent of JSON array order.

All units of one physical part remain adjacent. Duplicate references tie-break by part ID.

### 7.3 Layout constants

SVG user units are projection units, equivalent to CSS pixels:

```text
MIN_WIDTH       = 640
MIN_HEIGHT      = 320
LEFT_MARGIN     = 32
TOP_MARGIN      = 160
UNIT_WIDTH      = 280
UNIT_HEADER_H   = 32
PIN_ROW_H       = 22
UNIT_V_PADDING  = 8
UNIT_GAP_Y      = 18
NET_START_X     = 360
NET_PITCH_X     = 28
RIGHT_PADDING   = 96
BOTTOM_PADDING  = 32
```

For a unit with `P` pins:

```text
unit_height = UNIT_HEADER_H + 2 * UNIT_V_PADDING + P * PIN_ROW_H

pin_y(i) =
  unit_y
  + UNIT_HEADER_H
  + UNIT_V_PADDING
  + PIN_ROW_H / 2
  + i * PIN_ROW_H
```

All pin terminals are on the unit's right edge:

```text
pin_x = LEFT_MARGIN + UNIT_WIDTH = 312
```

Electrical type remains visible through text, CSS class, and `data-pin-type`; the layout does not infer left/right semantics.

For net index `N`:

```text
rail_x = NET_START_X + N * NET_PITCH_X
```

A net rail runs from `min(endpoint_y) - 6` through `max(endpoint_y) + 6`. A one-pin net therefore receives a 12-unit rail.

Each endpoint gets:

```text
M pin_x pin_y H rail_x
```

Only its own net rail receives a junction circle. Crossings with other rails are not junctions.

### 7.4 No-connect and open markers

- Netted pin: wire plus terminal/junction circles.
- Declared no-connect: an X marker immediately to the right of the terminal; no wire.
- Undeclared open: a short stub ending in an open circle; no wire.
- One-pin net still renders as a net and is separately flagged by ERC.

### 7.5 ViewBox

```text
width =
  max(
    MIN_WIDTH,
    last_net_rail_x + RIGHT_PADDING
  )

height =
  max(
    MIN_HEIGHT,
    bottom_of_last_unit + BOTTOM_PADDING
  )
```

No parts/nets produces exactly:

```xml
viewBox="0 0 640 320"
```

All coordinates and dimensions are decimal integers without fractional output.

### 7.6 SVG IDs

Use base64url-without-padding tokens for project-domain identifiers:

```text
dom_token(value) = base64url_no_padding(value UTF-8)
```

IDs:

```text
part--{part-token}
unit--{part-token}--{unit-token}
pin--{part-token}--{pin-token}
net--{net-token}
net-wires--{net-token}
wire--{net-token}--{part-token}--{pin-token}
nc--{part-token}--{pin-token}
open--{part-token}--{pin-token}
```

Raw IDs, references, names, values, and pin numbers remain available as XML-escaped `data-*` attributes and text.

### 7.7 Exact document contract

```xml
<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg"
     viewBox="0 0 W H"
     width="W"
     height="H"
     role="img"
     aria-labelledby="wiring-title wiring-desc"
     data-project-id="..."
     data-revision="...">
  <title id="wiring-title">...</title>
  <desc id="wiring-desc">...</desc>
  <style>...</style>
  <g id="layer-background">...</g>
  <g id="layer-net-rails">...</g>
  <g id="layer-wires">...</g>
  <g id="layer-symbols">...</g>
  <g id="layer-markers">...</g>
  <g id="layer-labels">...</g>
</svg>
```

Requirements:

- Exact group order above.
- XML declaration present.
- UTF-8 and LF line endings.
- Exactly one trailing newline.
- Fixed embedded CSS; no external resources.
- Attribute emission order fixed by `svg.rs`.
- Text and attributes escape `&`, `<`, `>`, `"`, and `'`.
- No timestamps, random IDs, comments, or host-specific paths.
- Response `Content-Type` is exactly `image/svg+xml`.
- No layout positions are stored in the project, operation log, or asset store.

---

## 8. Phase 3 API Surface

Register exactly:

| Method | Path | Response |
|---|---|---|
| `POST` | `/api/v1/part-types` | `201 PartType` |
| `GET` | `/api/v1/part-types/:id/versions/:version` | `200 PartType` |
| `POST` | `/api/v1/footprints` | `201 Footprint` |
| `GET` | `/api/v1/footprints/:id/versions/:version` | `200 Footprint` |
| `GET` | `/api/v1/projects/:id/parts` | Frozen `PartsResponse` |
| `GET` | `/api/v1/projects/:id/nets` | Frozen `NetsResponse` |
| `GET` | `/api/v1/projects/:id/checks` | Frozen `ChecksEnvelope` |
| `GET` | `/api/v1/projects/:id/render/wiring.svg` | `image/svg+xml` |

The currently visible frozen read-model schemas contain:

```json
{
  "project_id": "proj_example",
  "revision": 1,
  "parts": []
}
```

and:

```json
{
  "project_id": "proj_example",
  "revision": 1,
  "nets": [],
  "net_classes": []
}
```

Do not add resolved assets, placements, fab state, connectivity, or no-connect arrays to those responses unless the final landed frozen schema requires them. Exact assets remain available through their versioned GET routes; the full project snapshot contains no-connects.

All database work remains under `spawn_blocking`. Rendering should happen in the same blocking task after restoring the snapshot and assets, so large SVG generation does not block Tokio workers.

---

## 9. Conformance Extension

### 9.1 Frozen v1 harness

Do not alter the frozen capability enum.

Phase 3 enables the already-reserved `resolve_binding` capability in `CoreTarget`. It must pass the existing fixtures for:

- Non-identical pin and pad numbers.
- One-to-many mapping.
- Unmapped mechanical pads.
- Unresolved net pin.
- Ambiguous pad mapping.

Do not enable `resolve_footprint`; that remains Phase 4.

### 9.2 Separate Phase 3 suite

`okpcb-phase3-conformance` reuses canonical comparison/reporting but has a private enum:

```rust
enum Phase3Capability {
    Erc,
    WiringSvg,
}
```

It does not refer to `conformance-fixture.schema.json` and does not modify `fixtures/v1/manifest.json`.

Each ERC case is self-contained:

```json
{
  "case_version": 1,
  "id": "erc.open-pin",
  "kind": "erc",
  "description": "An undeclared logical open is an error",
  "footprints": [],
  "part_types": [],
  "project": {},
  "expect": {
    "erc": {
      "status": "fail",
      "errors": [],
      "warnings": []
    }
  }
}
```

The runner:

- Validates embedded assets and snapshot against frozen schemas.
- Verifies asset digests.
- Executes the production ERC engine.
- Validates expected/actual ERC against `CheckSection`.
- Compares every field exactly.

The wiring case:

- Embeds assets and project.
- References `multi-unit.expected.svg`.
- Compares exact bytes and SHA-256.
- Parses actual and expected SVG.
- Verifies all IDs are unique and every net/NC endpoint is represented.

### 9.3 Required ERC fixtures

| Fixture | Expected proof |
|---|---|
| `open-pin` | `ERC_PIN_UNDECLARED_OPEN` |
| `single-pin-net` | `ERC_NET_SINGLE_PIN` |
| `shorted-output` | One `ERC_OUTPUT_OUTPUT_CONFLICT` |
| `duplicate-reference` | One grouped `ERC_DUPLICATE_REFERENCE` |
| `missing-pin-pad-map` | `ERC_PIN_PAD_UNRESOLVED` |
| `power-input-undriven` | `ERC_POWER_INPUT_UNDRIVEN` |
| `power-output-conflict` | `ERC_POWER_OUTPUT_CONFLICT` |
| `no-connect-ok` | Mapped declared NC produces no open/error |

`duplicate-reference` calls the ERC engine directly. If landed frozen semantics blocks duplicate references, the reducer test must assert rejection while this defensive engine fixture still proves detection; that contract inconsistency must be documented by Kimi.

### 9.4 Wiring fixture

`multi-unit.case.json` must include:

- One physical part with units `A`, `B`, and `POWER`.
- A second single-unit passive part.
- At least two nets.
- One explicit no-connect.
- One undeclared open.
- A pin number containing `+` to test object/DOM encoding.
- XML-sensitive text such as `A&B <test>`.

The expected SVG pins:

- Exact viewBox.
- Exact group and element IDs.
- Unit adjacency.
- Net-rail positions.
- Pin rows.
- Wire paths.
- Junctions.
- No-connect/open markers.
- Escaped text.
- Final newline.

### 9.5 ERC mutation sentinels

Required mutants:

| Mutant | Killed by |
|---|---|
| Skip unnetted pins | `open-pin` |
| Treat one-pin net as connected | `single-pin-net` |
| Do not classify output as a strong driver | `shorted-output` |
| Ignore duplicate references | `duplicate-reference` |
| Assume pin number equals pad number | `missing-pin-pad-map` |
| Ignore no-connect set | `no-connect-ok` |
| Treat `power_in` as ordinary input | `power-input-undriven` |
| Permit multiple `power_out` pins | `power-output-conflict` |
| Include message in diagnostic-ID hash | Diagnostic stability test |

Each sentinel asserts the exact fixture ID and first differing JSON Pointer.

---

## 10. Required Tests

### Contracts

- Every Phase 3 wire type round-trips and validates.
- Unknown fields fail.
- Digest known vectors.
- Digest omission removes only top-level `digest`.
- Key order/whitespace do not alter digest.
- Array reorder does alter digest.
- Nested footprint digest affects part-type digest.
- Unicode values survive canonicalization.
- Full storage hash detects tampering.

### Asset validation

- Valid SMD/PTH/NPTH inventory.
- Duplicate pad, pin, unit, binding, and map entries reject.
- Every pin occurs in exactly one unit.
- Missing footprint rejects part-type POST.
- Footprint digest mismatch rejects.
- Non-identical pin/pad numbers resolve.
- One pin maps to multiple pads.
- Pad cannot map to two pins.
- NPTH cannot map to a logical pin.
- Partial binding stores successfully and later yields ERC.
- Same asset POST is idempotent.
- Same identity/different content conflicts.
- Two concurrent identical POSTs create one row and both succeed.
- Two concurrent conflicting POSTs produce one success and one conflict.

### Reducer

- All eleven Phase 3 operations succeed in valid cases.
- All still-deferred operations remain `SEMANTIC_INVALID`.
- Operations execute against prior items in the same batch.
- Mixed valid/invalid batch rolls back completely.
- Base snapshot remains byte-identical.
- Add part creates one fab row.
- Remove part removes its fab row.
- Remove operations never cascade.
- Pin may belong to only one net.
- Pin cannot be netted and no-connected.
- `set_no_connect` is state-idempotent.
- Add/update net requires net class.
- Connected pins require conductive pad mapping.
- Net class removal with users fails.
- Migration preserves ID/reference/value/fab.
- Migration blocks missing connected pins or maps.
- Migration may add new open-pin diagnostics.
- Project arrays remain canonical.
- Repeated reduction is byte-identical.

### ERC

- One exact test per stable code.
- Case-sensitive references.
- Group diagnostics, not pairwise duplicates.
- Open collector/tri-state combinations do not falsely conflict.
- Output plus power output conflicts.
- Power input with power output passes.
- Explicit no-connect suppresses only open diagnostics.
- Diagnostic IDs ignore message wording.
- Diagnostic IDs change when objects/measurements change.
- Full evaluation equals incremental-hook fallback.
- Added/removed deltas are exact.
- `strict_drc: true` does not reject new ERC errors.

### Persistence/replay

- Migration applies once.
- Asset/dependency rows are immutable.
- `project_asset_refs` matches the candidate head.
- Failed commit leaves project refs unchanged.
- Restore verifies every asset hash/digest/dependency.
- Missing/corrupt replay asset is internal corruption.
- Snapshot-plus-log restore equals genesis replay for mixed circuit operations.
- Replay after restart emits identical checks and SVG.
- Historical operations resolve their exact old asset versions.
- New library versions do not alter old project output.

### API

- Every endpoint status/media type.
- Asset POST/GET and conflict behavior.
- Circuit operations through real Axum router.
- Parts/nets wrappers match frozen schemas exactly.
- Checks envelope validates.
- Wiring response is raw SVG, not JSON.
- Unknown asset/project returns `404`.
- All JSON responses are canonical.
- No package-binding endpoint exists.
- No Phase 4+ route becomes active.

### Wiring projection

- Empty circuit exact `640 × 320`.
- Multi-unit exact golden SVG.
- Semantically equivalent array order gives identical SVG.
- Unique valid IDs.
- XML escaping.
- Pin containing `+`.
- Every endpoint produces one wire.
- NC produces one X and no wire.
- Undeclared open produces one open marker.
- Duplicate references remain distinguishable by part ID.
- No timestamps or nondeterministic bytes.
- Layout fields never enter the snapshot.

---

## 11. Worker/Reviewer Execution Order

### Stage 0 — Baseline and contract audit

**DeepSeek V4 Pro**

- Rebase onto completed Phase 2.
- Run Phase 1 and Phase 2 acceptance unchanged.
- Inventory final OpenAPI, semantics, lifecycle/error, checks, read-model, and conformance contracts.
- Confirm the asset POST bodies are complete PartType/Footprint documents.
- Record the duplicate-reference and missing-conformance-capability decisions.

**Kimi K3**

- Reject work if Phase 2 crates or frozen artifacts are absent.
- Confirm zero proposed edits under `spec/v1`, `fixtures/v1`, and `golden`.
- Resolve or escalate duplicate-reference semantics.
- Confirm `ASSET_VERSION_CONFLICT` is allowed by frozen error shape/OpenAPI.
- Confirm exact POST retry status against the final OpenAPI.

### Stage 1 — Wire types and immutable assets

**DeepSeek**

- Add exact Serde DTOs.
- Add canonical asset digest API.
- Implement footprint/part-type/package-binding validators.
- Implement pure `AssetCatalog` and binding resolver.
- Enable frozen `resolve_binding`.

**Kimi**

- Compare every DTO field/nullability with frozen schemas.
- Verify package bindings are embedded, not separate assets.
- Verify no pin=pad assumption.
- Independently recompute digest vectors.

### Stage 2 — Persistence and asset API

**DeepSeek**

- Add migration and typed asset repository.
- Add dependency/reference indexes.
- Add asset handlers and tests.
- Handle concurrent identical/conflicting POSTs.

**Kimi**

- Review exact SQLite constraints and triggers.
- Reject `INSERT OR REPLACE`.
- Verify every read rechecks hashes and body identities.
- Verify asset APIs bypass project revisions and leases.

### Stage 3 — Circuit reducer

**DeepSeek**

- Enable only the eleven Phase 3 operations.
- Add candidate-state indexes and preconditions.
- Maintain fab and project-asset aggregate invariants.
- Add `ChangeSet`.

**Kimi**

- Review operation order and rollback.
- Verify no cascading removes.
- Verify connected-pin mapping checks.
- Verify remaining operation discriminators stay deferred.

### Stage 4 — ERC and checks

**DeepSeek**

- Implement diagnostic/object-reference helpers.
- Implement full ERC.
- Integrate pre/post checks and diagnostic deltas.
- Add checks endpoint.

**Kimi**

- Independently calculate expected diagnostic IDs.
- Verify no projected coordinate enters diagnostics.
- Verify ERC does not participate in strict-DRC rejection.
- Review false-positive boundaries for analog/passive nets.

### Stage 5 — Wiring projection

**DeepSeek**

- Add `okpcb-projections`.
- Implement exact layout and SVG writer.
- Add render route and byte-level tests.

**Kimi**

- Compare constants, sorting, IDs, and group order.
- Parse SVG independently.
- Render repeatedly and compare hashes.
- Confirm no state mutation or persistence.

### Stage 6 — Conformance, replay, CI

**DeepSeek**

- Add separate Phase 3 suite and fixtures.
- Add ERC mutants.
- Add mixed-operation replay/restart tests.
- Add `phase3.yml`.
- Run full Cargo and curl chains.

**Kimi**

- Run chains independently.
- Confirm every mutant is killed by its named fixture.
- Confirm exact SVG survives restart.
- Confirm no ignored tests or blessed-output command.
- Confirm `git diff -- spec/v1 fixtures/v1 golden` is empty.

---

## 12. Acceptance Criteria

Phase 3 is complete only when:

1. Phase 1 and Phase 2 remain green.
2. Frozen schemas/OpenAPI/semantics are unchanged.
3. Footprints and part types are immutable exact-version resources.
4. Package bindings remain embedded in part types.
5. Digest computation exactly omits only top-level `digest`.
6. Identical asset retries are idempotent; conflicting identities return `409`.
7. Projects pin exact part types and transitively exact footprints.
8. All eleven Phase 3 operation types are enabled.
9. Every Phase 4+ operation remains explicitly deferred.
10. Reducer remains deterministic and I/O-free.
11. Removes never cascade.
12. Migration preserves instance identity and requires endpoint integrity.
13. Explicit no-connects are distinct from nets and undeclared opens.
14. All required ERC codes are stable and deterministic.
15. ERC recomputes on every batch and GET.
16. Diagnostic deltas survive persistence/replay unchanged.
17. `strict_drc` never rejects an ERC-only change.
18. Existing projects cannot change when new asset versions are posted.
19. `resolve_binding` conformance is production-required and green.
20. All required ERC mutants are killed.
21. Wiring SVG is exact-byte deterministic.
22. Multi-unit parts render as adjacent units of one physical part.
23. SVG IDs are stable, unique, and reversible.
24. No wiring positions are persisted.
25. Checks/read-model/SVG endpoints use exact frozen media contracts.
26. Restart and genesis replay produce identical snapshot, checks, and SVG.
27. No package-binding endpoint, geometry renderer, copper engine, or KiCad path is introduced.
28. No files under `golden/` change.

---

## 13. Exact Cargo Acceptance Chain

```sh
set -euo pipefail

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
  -p okpcb-contracts \
  --test asset_digest

cargo test \
  --locked \
  -p okpcb-contracts \
  --test asset_wire_roundtrip

cargo test \
  --locked \
  -p okpcb-core \
  --test asset_validation

cargo test \
  --locked \
  -p okpcb-core \
  --test circuit_reducer_phase3

cargo test \
  --locked \
  -p okpcb-core \
  --test circuit_batch_atomicity

cargo test \
  --locked \
  -p okpcb-core \
  --test erc_phase3

cargo test \
  --locked \
  -p okpcb-core \
  --test diagnostic_stability

cargo test \
  --locked \
  -p okpcb-persistence

cargo test \
  --locked \
  -p okpcb-persistence \
  --test phase3_replay

cargo test \
  --locked \
  -p okpcb-projections

cargo test \
  --locked \
  -p okpcb-projections \
  --test wiring_determinism

cargo test \
  --locked \
  -p okpcb-api

cargo test \
  --locked \
  -p okpcb-conformance \
  --test phase3_conformance

cargo test \
  --locked \
  -p okpcb-conformance \
  --test phase3_mutation_sentinels

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-conformance \
  -- validate \
  --fixtures fixtures/v1

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-conformance \
  -- self-test \
  --fixtures fixtures/v1

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-conformance \
  -- run \
  --target core \
  --fixtures fixtures/v1 \
  --require-capability normalize_angle \
  --require-capability transform_geometry \
  --require-capability resolve_layers \
  --require-capability resolve_binding

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-phase3-conformance \
  -- validate \
  --fixtures fixtures/phase3

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-phase3-conformance \
  -- self-test \
  --fixtures fixtures/phase3

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-phase3-conformance \
  -- run \
  --target phase3 \
  --fixtures fixtures/phase3 \
  --require erc \
  --require wiring_svg

# Repeat determinism-sensitive suites.
cargo test --locked -p okpcb-persistence --test phase3_replay
cargo test --locked -p okpcb-projections --test wiring_determinism
cargo test --locked -p okpcb-conformance --test phase3_mutation_sentinels

git diff --exit-code -- spec/v1 fixtures/v1 golden
```

---

## 14. Exact Curl Smoke Chain

This uses the checked-in API test assets with real declared digests.

```sh
set -euo pipefail

RUN_DIR="$(mktemp -d)"
DB_PATH="${RUN_DIR}/okpcb.sqlite"
PORT=38127
BASE="http://127.0.0.1:${PORT}/api/v1"
DATA="crates/api/tests/data/phase3"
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

json_field() {
  python3 -c "import json,sys; print(json.load(sys.stdin)$1)"
}

start_server

# Create footprint.
STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/footprint.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/footprint-two-pad-v1.json" \
    "${BASE}/footprints"
)"
test "${STATUS}" = "201"

# Exact asset retry is idempotent.
STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/footprint-retry.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/footprint-two-pad-v1.json" \
    "${BASE}/footprints"
)"
test "${STATUS}" = "201"
cmp "${RUN_DIR}/footprint.json" "${RUN_DIR}/footprint-retry.json"

FP_DIGEST="$(
  python3 -c \
    'import json,sys; print(json.load(open(sys.argv[1]))["digest"])' \
    "${DATA}/footprint-two-pad-v1.json"
)"

curl -sS \
  "${BASE}/footprints/fp_phase3_two_pad/versions/1" \
  >"${RUN_DIR}/footprint-get.json"

cmp "${RUN_DIR}/footprint.json" "${RUN_DIR}/footprint-get.json"

# Bad declared digest under a new identity.
python3 - "${DATA}/footprint-two-pad-v1.json" \
  "${RUN_DIR}/bad-digest.json" <<'PY'
import json, sys
obj = json.load(open(sys.argv[1]))
obj["id"] = "fp_bad_digest"
obj["digest"] = "sha256:" + ("0" * 64)
json.dump(obj, open(sys.argv[2], "w"), sort_keys=True, separators=(",", ":"))
PY

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/bad-digest-response.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/bad-digest.json" \
    "${BASE}/footprints"
)"
test "${STATUS}" = "422"

python3 - "${RUN_DIR}/bad-digest-response.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["error"]["code"] == "SEMANTIC_INVALID"
assert body["error"]["path"] == "/digest"
PY

# Create part-type versions.
for VERSION in 1 2; do
  STATUS="$(
    curl -sS \
      -o "${RUN_DIR}/part-type-v${VERSION}.json" \
      -w '%{http_code}' \
      -X POST \
      -H 'Content-Type: application/json' \
      --data-binary "@${DATA}/part-type-buffer-v${VERSION}.json" \
      "${BASE}/part-types"
  )"
  test "${STATUS}" = "201"
done

PT1_DIGEST="$(
  python3 -c \
    'import json,sys; print(json.load(open(sys.argv[1]))["digest"])' \
    "${DATA}/part-type-buffer-v1.json"
)"
PT2_DIGEST="$(
  python3 -c \
    'import json,sys; print(json.load(open(sys.argv[1]))["digest"])' \
    "${DATA}/part-type-buffer-v2.json"
)"

# Same identity, valid changed content -> conflict.
python3 - "${DATA}/part-type-buffer-v1.json" \
  "${RUN_DIR}/part-type-conflict.json" <<'PY'
import hashlib, json, sys
obj = json.load(open(sys.argv[1]))
obj["name"] = "Conflicting immutable body"
unsigned = dict(obj)
unsigned.pop("digest")
canonical = json.dumps(
    unsigned,
    ensure_ascii=False,
    sort_keys=True,
    separators=(",", ":"),
).encode("utf-8")
obj["digest"] = "sha256:" + hashlib.sha256(canonical).hexdigest()
json.dump(
    obj,
    open(sys.argv[2], "w"),
    ensure_ascii=False,
    sort_keys=True,
    separators=(",", ":"),
)
PY

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/asset-conflict.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/part-type-conflict.json" \
    "${BASE}/part-types"
)"
test "${STATUS}" = "409"

python3 - "${RUN_DIR}/asset-conflict.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["error"]["code"] == "ASSET_VERSION_CONFLICT"
PY

# Create project.
STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/project.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    -d '{"name":"Phase 3 smoke"}' \
    "${BASE}/projects"
)"
test "${STATUS}" = "201"

PROJECT_ID="$(
  python3 -c \
    'import json,sys; print(json.load(sys.stdin)["id"])' \
    <"${RUN_DIR}/project.json"
)"

# Add class, two parts, a valid output->input net, and two NC declarations.
cat >"${RUN_DIR}/circuit.json" <<JSON
{
  "op_id": "op_phase3_circuit_1",
  "author": "curl:phase3",
  "expected_revision": 0,
  "strict_drc": true,
  "operations": [
    {
      "type": "add_net_class",
      "net_class": {
        "id": "signal",
        "track_width_um": 200,
        "clearance_um": 200,
        "via_diameter_um": 600,
        "via_drill_um": 300,
        "layer_preference": ["F.Cu", "B.Cu"]
      }
    },
    {
      "type": "add_part",
      "part": {
        "id": "part_u1",
        "reference": "U1",
        "value": "BUFFER",
        "part_type": {
          "id": "pt_phase3_buffer",
          "version": 1,
          "digest": "${PT1_DIGEST}"
        },
        "package_variant_id": "pkg_two_pad"
      }
    },
    {
      "type": "add_part",
      "part": {
        "id": "part_u2",
        "reference": "U2",
        "value": "BUFFER",
        "part_type": {
          "id": "pt_phase3_buffer",
          "version": 1,
          "digest": "${PT1_DIGEST}"
        },
        "package_variant_id": "pkg_two_pad"
      }
    },
    {
      "type": "add_net",
      "net": {
        "id": "net_signal",
        "name": "SIGNAL",
        "net_class_id": "signal",
        "pins": [
          {"part_id": "part_u1", "pin_number": "1"},
          {"part_id": "part_u2", "pin_number": "2"}
        ]
      }
    },
    {
      "type": "set_no_connect",
      "pin": {"part_id": "part_u1", "pin_number": "2"},
      "present": true
    },
    {
      "type": "set_no_connect",
      "pin": {"part_id": "part_u2", "pin_number": "1"},
      "present": true
    }
  ]
}
JSON

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/circuit-result.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/circuit.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)"
test "${STATUS}" = "200"

python3 - "${RUN_DIR}/circuit-result.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 1
assert body["persisted"] is True
assert body["replayed"] is False
assert body["diagnostic_delta"]["added"] == []
assert body["diagnostic_delta"]["removed"] == []
PY

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/checks" \
  >"${RUN_DIR}/checks-pass.json"

python3 - "${RUN_DIR}/checks-pass.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 1
assert body["erc"] == {"status": "pass", "errors": [], "warnings": []}
PY

# Create an output-output conflict. strict_drc must not reject ERC.
cat >"${RUN_DIR}/conflict.json" <<JSON
{
  "op_id": "op_phase3_conflict_2",
  "author": "curl:phase3",
  "expected_revision": 1,
  "strict_drc": true,
  "operations": [
    {
      "type": "set_no_connect",
      "pin": {"part_id": "part_u2", "pin_number": "1"},
      "present": false
    },
    {
      "type": "update_net",
      "net": {
        "id": "net_signal",
        "name": "SIGNAL",
        "net_class_id": "signal",
        "pins": [
          {"part_id": "part_u1", "pin_number": "1"},
          {"part_id": "part_u2", "pin_number": "1"},
          {"part_id": "part_u2", "pin_number": "2"}
        ]
      }
    }
  ]
}
JSON

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/conflict-result.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/conflict.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)"
test "${STATUS}" = "200"

python3 - "${RUN_DIR}/conflict-result.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 2
codes = {d["code"] for d in body["diagnostic_delta"]["added"]}
assert "ERC_OUTPUT_OUTPUT_CONFLICT" in codes
PY

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/checks" \
  >"${RUN_DIR}/checks-fail.json"

python3 - "${RUN_DIR}/checks-fail.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["erc"]["status"] == "fail"
codes = {d["code"] for d in body["erc"]["errors"]}
assert "ERC_OUTPUT_OUTPUT_CONFLICT" in codes
PY

# Explicit asset migration.
cat >"${RUN_DIR}/migration.json" <<JSON
{
  "op_id": "op_phase3_migrate_3",
  "author": "curl:phase3",
  "expected_revision": 2,
  "strict_drc": false,
  "operations": [
    {
      "type": "migrate_part_asset",
      "part_id": "part_u2",
      "part_type": {
        "id": "pt_phase3_buffer",
        "version": 2,
        "digest": "${PT2_DIGEST}"
      },
      "package_variant_id": "pkg_two_pad"
    }
  ]
}
JSON

curl -sS \
  -X POST \
  -H 'Content-Type: application/json' \
  --data-binary "@${RUN_DIR}/migration.json" \
  "${BASE}/projects/${PROJECT_ID}/ops" \
  >"${RUN_DIR}/migration-result.json"

python3 - "${RUN_DIR}/migration-result.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 3
PY

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/parts" \
  >"${RUN_DIR}/parts.json"

python3 - "${RUN_DIR}/parts.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
parts = {p["id"]: p for p in body["parts"]}
assert parts["part_u1"]["part_type"]["version"] == 1
assert parts["part_u2"]["part_type"]["version"] == 2
PY

# Repair the ERC conflict.
cat >"${RUN_DIR}/repair.json" <<JSON
{
  "op_id": "op_phase3_repair_4",
  "author": "curl:phase3",
  "expected_revision": 3,
  "strict_drc": true,
  "operations": [
    {
      "type": "update_net",
      "net": {
        "id": "net_signal",
        "name": "SIGNAL",
        "net_class_id": "signal",
        "pins": [
          {"part_id": "part_u1", "pin_number": "1"},
          {"part_id": "part_u2", "pin_number": "2"}
        ]
      }
    },
    {
      "type": "set_no_connect",
      "pin": {"part_id": "part_u2", "pin_number": "1"},
      "present": true
    }
  ]
}
JSON

curl -sS \
  -X POST \
  -H 'Content-Type: application/json' \
  --data-binary "@${RUN_DIR}/repair.json" \
  "${BASE}/projects/${PROJECT_ID}/ops" \
  >"${RUN_DIR}/repair-result.json"

python3 - "${RUN_DIR}/repair-result.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 4
assert body["diagnostic_delta"]["removed"]
PY

# Non-cascading remove precondition through dry-run.
cat >"${RUN_DIR}/remove-dependent.json" <<JSON
{
  "op_id": "op_phase3_remove_invalid",
  "author": "curl:phase3",
  "expected_revision": 4,
  "strict_drc": false,
  "operations": [
    {
      "type": "remove_part",
      "part_id": "part_u1"
    }
  ]
}
JSON

STATUS="$(
  curl -sS \
    -o "${RUN_DIR}/remove-dependent-response.json" \
    -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/remove-dependent.json" \
    "${BASE}/projects/${PROJECT_ID}/ops/validate"
)"
test "${STATUS}" = "422"

# Wiring projection.
curl -sS \
  -D "${RUN_DIR}/wiring.headers" \
  -o "${RUN_DIR}/wiring-before.svg" \
  "${BASE}/projects/${PROJECT_ID}/render/wiring.svg"

tr -d '\r' <"${RUN_DIR}/wiring.headers" |
  grep -Eiq '^content-type: image/svg\+xml$'

grep -F 'viewBox="0 0 ' "${RUN_DIR}/wiring-before.svg"
grep -F 'id="layer-net-rails"' "${RUN_DIR}/wiring-before.svg"
grep -F 'id="layer-wires"' "${RUN_DIR}/wiring-before.svg"
grep -F 'id="layer-symbols"' "${RUN_DIR}/wiring-before.svg"
grep -F 'id="layer-markers"' "${RUN_DIR}/wiring-before.svg"
grep -F 'data-part-id="part_u1"' "${RUN_DIR}/wiring-before.svg"
grep -F 'data-revision="4"' "${RUN_DIR}/wiring-before.svg"

SVG_HASH_BEFORE="$(
  sha256sum "${RUN_DIR}/wiring-before.svg" | awk '{print $1}'
)"

# Restart and prove persistence/projection determinism.
kill "${SERVER_PID}"
wait "${SERVER_PID}" || true
SERVER_PID=""
start_server

curl -sS \
  -D "${RUN_DIR}/restart.headers" \
  -o "${RUN_DIR}/restart-project.json" \
  "${BASE}/projects/${PROJECT_ID}"

tr -d '\r' <"${RUN_DIR}/restart.headers" |
  grep -Fxi 'etag: "rev-4"'

curl -sS \
  -o "${RUN_DIR}/wiring-after.svg" \
  "${BASE}/projects/${PROJECT_ID}/render/wiring.svg"

SVG_HASH_AFTER="$(
  sha256sum "${RUN_DIR}/wiring-after.svg" | awk '{print $1}'
)"

test "${SVG_HASH_BEFORE}" = "${SVG_HASH_AFTER}"
cmp "${RUN_DIR}/wiring-before.svg" "${RUN_DIR}/wiring-after.svg"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/checks" \
  >"${RUN_DIR}/checks-after-restart.json"

python3 - "${RUN_DIR}/checks-after-restart.json" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body["revision"] == 4
assert body["erc"] == {"status": "pass", "errors": [], "warnings": []}
PY
```

---

## 15. Risks and Mitigations

| Risk | Mitigation |
|---|---|
| Current checkout is an incomplete/moving Phase 1 tree | Hard baseline gate; implement only after committed green Phase 2 |
| Duplicate-reference contract contradiction | DESIGN-first decision; Kimi audits landed semantics and escalates rather than silently changing v1 |
| Frozen fixture enum has no ERC/SVG capability | Separate Phase 3 suite and binary; no frozen schema changes |
| Package binding is accidentally modeled as a third top-level asset | Keep it embedded; version/digest transitively follows part type |
| Digest implementations disagree | One contracts implementation used by API, persistence, tests, and curl fixtures |
| Asset array order is silently normalized | RFC 8785 only; preserve array order |
| Same-version concurrent POST race | `BEGIN IMMEDIATE`, unique key, reload-and-compare after uniqueness conflict |
| Reducer performs asset-store I/O | Persistence eagerly constructs immutable `AssetCatalog` |
| Replay depends on “latest” assets | Resolve only exact refs from snapshots and envelopes |
| A partial binding becomes silently routable | Allow storage/add-part, but block net endpoint use and emit ERC |
| Object refs break on `+` pin numbers | Reversible base64url pin/pad tokens |
| Diagnostic IDs churn when prose changes | Exclude message from identity hash |
| ERC over-reports passive analog nets | Restrict driver checks to explicit output/power rules |
| No-connect hides a broken package | Suppress open only; mapping ERC remains |
| ERC is accidentally gated by `strict_drc` | Unit/API test commits new ERC with `strict_drc:true` |
| Wiring output depends on input array order | Explicit sort of every derived collection |
| SVG IDs collide or text injects XML | Base64url IDs plus complete XML escaping |
| Graph layout library introduces nondeterminism | Fixed in-tree integer layout; no external layout engine |
| Wiring positions leak into project state | Renderer receives immutable snapshot and emits bytes only |
| Phase 3 checks claim later physical validation | Empty placement/DRC state is exact; route summary explicitly models an unbuilt board |
| Migration silently rewrites circuit/copper | Replace only asset/binding refs and recompute diagnostics |
| New asset versions alter old projects | Exact pinned refs and immutable asset rows |
| Phase 3 drifts into footprint placement or copper | Keep `resolve_footprint`, placement, copper, DRC, and connectivity deferred |
