# 🧭 Phase 5 Implementation Plan — Spatial/Routing Checks and Explicit Regions

> **Scope:** This phase combines DESIGN.md §9 build items **5 — Spatial index + routing checks** and **6 — Zone intent + explicit regions**.
>
> **Worker/reviewer:** DeepSeek V4 Pro implements stage-by-stage. Kimi K3 independently reviews contracts, geometry vectors, determinism, mutation coverage, and strict-DRC behavior.
>
> **Baseline finding:** The inspected checkout is clean at `15bb667` and contains the Phase 2 implementation; Phase 3 and Phase 4 currently exist as plans only. Everything below is relative to a **completed, committed, green Phase 4 baseline** matching `docs/phase3-plan.md` and `docs/phase4-plan.md`. Do not implement Phase 5 directly on the current Phase 2 tree.
>
> Planning only; this document does not itself implement Phase 5.

---

## 🚧 0. Mandatory Contract-Reconciliation Gate

DeepSeek must not write Phase 5 production code until Kimi resolves and records the following.

### 0.1 Frozen connectivity fixtures cannot resolve their pads

The existing `fixtures/v1/connectivity/*.fixture.json` documents contain only:

- A `ProjectSnapshot`.
- Part-type asset references with placeholder zero digests.
- Placements.
- Copper.

They do **not** contain the immutable part-type and footprint documents needed to resolve placed pads. The frozen `connectivity_input` permits only `{net_id, project}`, so a conforming target cannot derive pad geometry without fixture-ID special cases or hidden assets.

There are related contradictions:

- Expected component `pins` arrays are always empty despite the field being required.
- `remaining_endpoints` is inconsistent between similar disconnected fixtures.
- Expected pad refs such as `part_a:pad:1` conflict with the always-base64url object-ref convention established in the Phase 3 plan.
- Some fixtures omit an isolated required pad from `components`.

**Required decision:**

1. **Recommended:** land a separately reviewed prerequisite repair that makes connectivity fixtures self-contained by adding exact part types and footprints to the capability input, with real digests, then corrects expected component pins, pad refs, and remaining endpoints.
2. If frozen v1 cannot be repaired, leave those fixtures unchanged and add the complete self-contained `fixtures/phase5` suite described below. However, Phase 5 cannot honestly claim the frozen `connectivity` capability is green.
3. Never infer synthetic pads from placement IDs or fixture names.

### 0.2 OpenAPI omits the query parameters

`openapi.yaml` declares `/spatial` and `/clearance`, but does not declare their query parameters. `docs/phase1-plan.md` does define the intended encodings:

```text
/spatial:
  bbox=min_x,min_y,max_x,max_y
  layers=F.Cu,B.Cu
  kinds=pad,trace,via
  include_geometry=true

/clearance:
  exactly one of point=x,y or path=x1,y1,x2,y2,...
  width_um required only for path
  layers=...
  required_clearance_um=...
  optional net_id
  optional ignore_objects CSV
```

**Required decision:** add these OpenAPI parameter declarations in a separate approved contract-repair commit. Production handlers must not invent an undocumented encoding.

### 0.3 Measured-length range contradiction

`Airwire.length_um` and `RouteSection.total_trace_um` use `NonNegativeLengthUm`, capped at `1_000_000_000`, while two legal coordinates may be more than that distance apart and aggregate trace length can exceed that value.

Kimi must choose one of:

- Introduce a response-only JSON-safe measured-length scalar.
- Add an explicit semantic project-extent/aggregate limit.
- Formally accept a narrower v1 operational domain.

Do not clamp, wrap, or silently emit schema-invalid responses.

### 0.4 Semantic clarifications to approve

These do not require payload changes, but must be approved and pinned by tests:

- Components are board-global and numbered after sorting by smallest object ref.
- All pads in a 1:many pin mapping are required and are **not** implicitly connected.
- `ViaRules.min_annular_ring_um` applies to vias and PTH pads because no separate PTH annular rule exists.
- Net-class via diameter/drill fields are minimums for that net.
- Candidate `connectivity_delta` is computed from member-set relationships, not numeric component-ID equality.
- `SpatialObject.geometry` uses the exact kind-specific shapes defined in §6.5.
- Zone intent creates no DRC reservation.

### 0.5 Gate exit criteria

Kimi records that:

- Phase 1–4 acceptance chains pass.
- The connectivity-fixture strategy is explicit.
- Spatial/clearance GET encodings are approved.
- Measured-length handling is approved.
- The approved `spec/v1`, `fixtures/v1`, and `golden/` baseline is immutable for the Phase 5 implementation commits.
- Phase 5 does not special-case fixture IDs or golden boards.

---

## 🎯 1. Scope and Non-Scope

### 1.1 Included

- Typed trace, via, zone-intent, region, spatial, clearance, candidate, connectivity, and ratsnest DTOs.
- Add/update/remove operations for all four copper object types.
- Exact structural geometry validation.
- Line and arc trace paths with round caps and joins.
- Deterministic broad-phase spatial indexing.
- Exact narrow-phase overlap and clearance predicates.
- Physical connectivity over pads, traces, vias, PTH barrels, and regions.
- Open, short, and dangling-copper diagnostics.
- Deterministic ratsnest.
- Copper, edge, drill, annular-ring, mask, and silk DRC.
- Candidate copper checking without persistence.
- Full and incremental-analysis seams.
- `strict_drc` enforcement in commit and dry-run.
- `GET /copper`, `/connectivity`, `/ratsnest`, `/spatial`, `/clearance`.
- `POST /copper/candidates/check`.
- Copper and zone-intent additions to board SVG.
- Frozen connectivity capability, subject to the Stage 0 repair.
- Private Phase 5 conformance and mutation suites.

### 1.2 Explicitly excluded

- Autorouting.
- Automatic placement.
- Automatic zone filling/pouring.
- Automatically generated thermal spokes.
- Automatic clipping of regions to zone intent.
- Blind/buried vias.
- Differential-pair, length-matching, impedance, RF, or USB constraints.
- Board PNG and occupancy text.
- Gerber/Excellon/BOM/CPL exporters.
- Browser editor.
- Any KiCad integration.

---

## 📁 2. Exact Repository Additions

Relative to the completed Phase 4 tree:

```text
.
├── .cargo/
│   └── config.toml                                  # modify: phase5 aliases
├── .github/
│   └── workflows/
│       └── phase5.yml                               # new
│
├── crates/
│   ├── contracts/
│   │   ├── src/
│   │   │   ├── lib.rs                              # modify
│   │   │   ├── schema_ids.rs                       # modify: all Phase 5 schema IDs
│   │   │   ├── validators.rs                       # modify: query/response validators
│   │   │   └── wire/
│   │   │       ├── mod.rs                          # modify
│   │   │       ├── copper.rs                       # new
│   │   │       ├── spatial.rs                      # new
│   │   │       ├── clearance.rs                    # new
│   │   │       ├── connectivity.rs                 # new
│   │   │       ├── ratsnest.rs                     # new
│   │   │       ├── candidate_check.rs              # new
│   │   │       ├── diagnostics.rs                  # modify: typed diagnostics/checks
│   │   │       ├── operations.rs                   # modify: typed copper variants
│   │   │       ├── project.rs                      # modify: typed Copper
│   │   │       └── read_models.rs                  # modify: CopperResponse
│   │   └── tests/
│   │       ├── copper_wire_roundtrip.rs            # new
│   │       ├── routing_query_wire.rs               # new
│   │       ├── connectivity_wire.rs                # new
│   │       └── phase5_operation_wire.rs            # new
│   │
│   ├── core/
│   │   ├── src/
│   │   │   ├── lib.rs                              # modify
│   │   │   ├── reducer.rs                          # modify
│   │   │   ├── operation_support.rs                # modify only at Stage 6
│   │   │   ├── reduce_error.rs                     # modify
│   │   │   ├── change_set.rs                       # modify/new per Phase 3 baseline
│   │   │   ├── analysis/
│   │   │   │   ├── mod.rs                         # new
│   │   │   │   ├── model.rs                       # new: derived board model
│   │   │   │   ├── build.rs                       # new: deterministic full build
│   │   │   │   └── delta.rs                       # new: incremental invalidation
│   │   │   ├── copper/
│   │   │   │   ├── mod.rs                         # new
│   │   │   │   ├── invariants.rs                  # new
│   │   │   │   ├── normalize.rs                   # new
│   │   │   │   ├── operations.rs                  # new
│   │   │   │   └── resolved.rs                    # new
│   │   │   ├── geometry/
│   │   │   │   ├── mod.rs                         # modify
│   │   │   │   ├── checked.rs                     # modify
│   │   │   │   ├── arc.rs                         # modify
│   │   │   │   ├── predicate.rs                   # new
│   │   │   │   ├── distance.rs                    # new
│   │   │   │   ├── witness.rs                     # new
│   │   │   │   ├── stroke.rs                      # new
│   │   │   │   ├── region.rs                      # new
│   │   │   │   └── boolean.rs                     # new: Clipper adapter seam
│   │   │   ├── spatial/
│   │   │   │   ├── mod.rs                         # new
│   │   │   │   ├── entry.rs                       # new
│   │   │   │   ├── grid.rs                        # new
│   │   │   │   ├── build.rs                       # new
│   │   │   │   └── query.rs                       # new
│   │   │   ├── connectivity/
│   │   │   │   ├── mod.rs                         # new
│   │   │   │   ├── node.rs                        # new
│   │   │   │   ├── union_find.rs                  # new
│   │   │   │   ├── build.rs                       # new
│   │   │   │   ├── shorts.rs                      # new
│   │   │   │   └── response.rs                    # new
│   │   │   ├── routing/
│   │   │   │   ├── mod.rs                         # new
│   │   │   │   ├── summary.rs                     # new
│   │   │   │   ├── ratsnest.rs                    # new
│   │   │   │   ├── clearance.rs                   # new
│   │   │   │   └── candidate.rs                   # new
│   │   │   ├── checks/
│   │   │   │   ├── mod.rs                         # modify
│   │   │   │   ├── diagnostic.rs                  # modify
│   │   │   │   ├── envelope.rs                    # modify
│   │   │   │   ├── route.rs                       # new
│   │   │   │   └── drc/
│   │   │   │       ├── mod.rs                     # new
│   │   │   │       ├── rules.rs                   # new
│   │   │   │       ├── copper.rs                  # new
│   │   │   │       ├── edge.rs                    # new
│   │   │   │       ├── vias.rs                    # new
│   │   │   │       ├── drills.rs                  # new
│   │   │   │       ├── mask.rs                    # new
│   │   │   │       ├── silk.rs                    # new
│   │   │   │       └── region_width.rs            # new
│   │   │   ├── footprint/
│   │   │   │   └── resolved.rs                    # modify: net/pin/material helpers
│   │   │   └── board/
│   │   │       └── invariants.rs                   # modify: copper dependencies
│   │   └── tests/
│   │       ├── copper_reducer_phase5.rs            # new
│   │       ├── copper_batch_atomicity.rs           # new
│   │       ├── overlap_predicates.rs               # new
│   │       ├── arc_overlap_phase5.rs               # new
│   │       ├── region_holes.rs                     # new
│   │       ├── spatial_index.rs                    # new
│   │       ├── spatial_vs_bruteforce.rs            # new
│   │       ├── clearance_queries.rs                # new
│   │       ├── connectivity_phase5.rs              # new
│   │       ├── connectivity_one_to_many.rs         # new
│   │       ├── ratsnest_phase5.rs                  # new
│   │       ├── drc_phase5.rs                       # new
│   │       ├── strict_drc_phase5.rs                # new
│   │       ├── candidate_checks.rs                 # new
│   │       ├── zone_region_semantics.rs            # new
│   │       └── incremental_analysis_oracle.rs      # new
│   │
│   ├── persistence/
│   │   ├── src/
│   │   │   ├── repository.rs                       # modify
│   │   │   ├── restore.rs                          # modify
│   │   │   ├── error.rs                            # modify: strict DRC diagnostics
│   │   │   └── analysis.rs                         # new: asset loading/core bridge
│   │   └── tests/
│   │       ├── phase5_replay.rs                    # new
│   │       └── strict_drc_atomicity.rs             # new
│   │
│   ├── projections/
│   │   ├── src/
│   │   │   └── board/
│   │   │       ├── model.rs                        # modify
│   │   │       ├── style.rs                        # modify
│   │   │       ├── svg.rs                          # modify
│   │   │       └── copper.rs                       # new
│   │   └── tests/
│   │       ├── board_copper_svg.rs                 # new
│   │       └── board_region_svg.rs                 # new
│   │
│   ├── api/
│   │   ├── src/
│   │   │   ├── lib.rs                              # modify: activate routes
│   │   │   ├── extract.rs                          # modify
│   │   │   ├── query.rs                            # new: strict GET decoding
│   │   │   └── handlers/
│   │   │       ├── mod.rs                          # modify
│   │   │       ├── checks.rs                       # modify
│   │   │       ├── copper.rs                       # new
│   │   │       ├── connectivity.rs                 # new
│   │   │       ├── ratsnest.rs                     # new
│   │   │       ├── spatial.rs                      # new
│   │   │       ├── clearance.rs                    # new
│   │   │       └── candidates.rs                   # new
│   │   └── tests/
│   │       ├── api_copper.rs                       # new
│   │       ├── api_connectivity.rs                 # new
│   │       ├── api_ratsnest.rs                     # new
│   │       ├── api_spatial.rs                      # new
│   │       ├── api_clearance.rs                    # new
│   │       ├── api_candidates.rs                   # new
│   │       ├── api_strict_drc.rs                   # new
│   │       └── data/phase5/
│   │           ├── footprint-routing-demo-v1.json
│   │           ├── part-type-routing-demo-v1.json
│   │           ├── smoke-setup-ops.json
│   │           ├── smoke-route-zone-ops.json
│   │           ├── smoke-add-region-ops.json
│   │           ├── smoke-strict-short-ops.json
│   │           ├── smoke-nonstrict-short-ops.json
│   │           └── smoke-candidate.json
│   │
│   └── conformance/
│       ├── src/
│       │   ├── target.rs                           # modify: connectivity
│       │   ├── lib.rs                              # modify
│       │   ├── phase5/
│       │   │   ├── mod.rs                         # new
│       │   │   ├── case.rs                        # new
│       │   │   ├── discover.rs                    # new
│       │   │   ├── runner.rs                      # new
│       │   │   └── target.rs                      # new
│       │   └── bin/
│       │       └── okpcb-phase5-conformance.rs     # new
│       └── tests/
│           ├── phase5_conformance.rs               # new
│           ├── phase5_mutation_sentinels.rs        # new
│           └── support/
│               └── phase5_mutants.rs               # new
│
└── fixtures/
    ├── v1/                                          # unchanged after approved repair
    └── phase5/
        ├── manifest.json
        ├── copper/
        ├── geometry/
        ├── spatial/
        ├── clearance/
        ├── connectivity/
        ├── ratsnest/
        ├── drc/
        ├── candidates/
        └── zones/
```

### 2.1 Crate/dependency decision

- Add **no new production crate**.
- Keep deterministic geometry, analysis, DRC, and connectivity in `okpcb-core`.
- Reuse the Phase 4 `clipper2-rust = "=1.1.0"` dependency only through `geometry/boolean.rs`.
- No R-tree crate, graph crate, floating-point geometry crate, ORM, or async database dependency.
- No SQLite migration is required; copper is already inside snapshots and generic operation envelopes.

---

## 🧱 3. Copper Wire Types and Reducer Operations

### 3.1 Exact trace shape

```json
{
  "id": "trace_signal_f",
  "net_id": "net_signal",
  "layer": "F.Cu",
  "width_um": 200,
  "start": {
    "x_um": 5000,
    "y_um": 5000
  },
  "path": [
    {
      "kind": "line",
      "to": {
        "x_um": 9000,
        "y_um": 5000
      }
    },
    {
      "kind": "arc",
      "to": {
        "x_um": 10000,
        "y_um": 6000
      },
      "center": {
        "x_um": 9000,
        "y_um": 6000
      },
      "direction": "ccw"
    }
  ]
}
```

Semantics:

- `start` supplies the first segment start.
- Each later segment starts at the preceding segment’s `to`.
- Trace material is the union of:
  - Every line/arc centerline thickened by `width_um / 2`.
  - A circular disk of that radius at every endpoint and join.
- This gives exact round caps and round joins.
- Odd widths use an exact half-micrometre rational radius.
- Trace paths may cross themselves; that is same-object copper and is not structural corruption.
- Zero-length lines and zero-sweep/full-circle arcs are invalid.

### 3.2 Exact via shape

```json
{
  "id": "via_signal_1",
  "net_id": "net_signal",
  "position": {
    "x_um": 10000,
    "y_um": 6000
  },
  "diameter_um": 600,
  "drill_um": 300,
  "span": [
    "F.Cu",
    "B.Cu"
  ]
}
```

V1 behavior:

- `span` is exactly `["F.Cu","B.Cu"]`.
- The span expands through every copper layer in the current stackup.
- One circular annulus exists on every expanded layer.
- One plated barrel joins all annuli.
- `diameter_um > drill_um` is blocking structural validation.
- Minimum diameter, drill, and annular-ring requirements are DRC, not structural rejection.

### 3.3 Exact zone-intent shape

Solid:

```json
{
  "id": "zone_gnd_f",
  "net_id": "net_gnd",
  "layer": "F.Cu",
  "boundary": {
    "rings": [
      [
        {"x_um": 1000, "y_um": 1000},
        {"x_um": 39000, "y_um": 1000},
        {"x_um": 39000, "y_um": 29000},
        {"x_um": 1000, "y_um": 29000}
      ]
    ]
  },
  "clearance_um": 200,
  "priority": 0,
  "thermal": {
    "mode": "solid"
  }
}
```

Thermal metadata:

```json
{
  "id": "zone_gnd_in1",
  "net_id": "net_gnd",
  "layer": "In1.Cu",
  "boundary": {
    "rings": [
      [
        {"x_um": 1000, "y_um": 1000},
        {"x_um": 39000, "y_um": 1000},
        {"x_um": 39000, "y_um": 29000},
        {"x_um": 1000, "y_um": 29000}
      ]
    ]
  },
  "clearance_um": 200,
  "priority": 10,
  "thermal": {
    "mode": "thermal",
    "spoke_count": 4,
    "spoke_width_um": 250,
    "gap_um": 200,
    "angle_offset_mdeg": 45000
  }
}
```

### 3.4 Exact conductive-region shape

```json
{
  "id": "region_gnd_in1_a",
  "zone_intent_id": "zone_gnd_in1",
  "net_id": "net_gnd",
  "layer": "In1.Cu",
  "rings": [
    [
      {"x_um": 1000, "y_um": 1000},
      {"x_um": 20000, "y_um": 1000},
      {"x_um": 20000, "y_um": 15000},
      {"x_um": 1000, "y_um": 15000}
    ],
    [
      {"x_um": 9000, "y_um": 5000},
      {"x_um": 9000, "y_um": 7000},
      {"x_um": 11000, "y_um": 7000},
      {"x_um": 11000, "y_um": 5000}
    ]
  ]
}
```

- Ring 0 is the outer ring.
- Remaining rings are holes.
- Outer ring canonical winding is CCW.
- Hole winding is CW.
- The closing point is implicit and must not be repeated.
- Hole interiors are void; a hole boundary is part of the closed copper boundary.
- `zone_intent_id` may be null.
- If non-null, its zone must exist and final candidate state must have matching net and layer.

### 3.5 Exact operation wrappers

| Operation | Exact item payload |
|---|---|
| Add trace | `{"type":"add_trace","trace":Trace}` |
| Update trace | `{"type":"update_trace","trace":Trace}` |
| Remove trace | `{"type":"remove_trace","trace_id":"..."}` |
| Add via | `{"type":"add_via","via":Via}` |
| Update via | `{"type":"update_via","via":Via}` |
| Remove via | `{"type":"remove_via","via_id":"..."}` |
| Add intent | `{"type":"add_zone_intent","zone_intent":ZoneIntent}` |
| Update intent | `{"type":"update_zone_intent","zone_intent":ZoneIntent}` |
| Remove intent | `{"type":"remove_zone_intent","zone_intent_id":"..."}` |
| Add region | `{"type":"add_region","region":ConductiveRegion}` |
| Update region | `{"type":"update_region","region":ConductiveRegion}` |
| Remove region | `{"type":"remove_region","region_id":"..."}` |

### 3.6 Common add/update preconditions

Before adding trace, via, intent, or region:

- Outline is non-empty and structurally valid.
- Stackup is complete.
- Rules are non-null.
- Referenced net exists.
- Referenced layer is in the stackup.
- ID is unique across all four copper collections.
- Coordinates and derived bounds remain representable.
- Geometry complexity limits hold.

Add:

- Fails if any copper collection already contains that ID.
- Inserts into its ID-sorted collection.

Update:

- The object’s embedded `id` identifies the existing object.
- It must exist in the matching collection.
- IDs cannot be renamed because there is no separate old-ID field.
- An ID belonging to another copper kind is an ID/type conflict.
- Replaces the complete object and preserves collection sorting.

Remove:

- Target must exist.
- Removes only that object.
- Never cascades.

Item-result object IDs are exactly the trace/via/zone/region IDs.

### 3.7 Trace structural validation

Blocking failures include:

- Empty path.
- Zero-length line.
- Arc start equal to arc end.
- Arc start/end squared distances from center differ.
- Derived bounds exceed the supported coordinate domain.
- Layer missing from stackup.
- Net missing.
- Geometry-complexity limit exceeded.

Not blocking unless `strict_drc` rejects the resulting diagnostics:

- Width below global or net-class minimum.
- Edge-clearance violation.
- Other-net clearance violation.
- Dangling trace.
- Open net.

Use precise paths such as:

```text
/operations/3/trace/path/1
/operations/3/trace/layer
/operations/3/trace/net_id
```

### 3.8 Via structural validation

Blocking:

- Net/layer context missing.
- Span differs from `["F.Cu","B.Cu"]`.
- Diameter is not strictly greater than drill.
- Annulus bounds overflow.

Persistent DRC rather than blocking:

- Diameter below effective minimum.
- Drill below effective minimum.
- Annular ring below minimum.
- Hole/edge or hole/hole violation.

### 3.9 Polygon structural validation

For zone boundaries and regions:

- At least one ring.
- Each ring has at least three distinct points.
- No repeated closing point.
- No zero-length edge.
- No self-crossing, self-touch, duplicate edge, or zero area.
- Holes are strictly inside outer ring.
- Holes do not touch, overlap, or nest.
- Normalize winding only; do not simplify vertices or generate fill.
- Preserve submitted ring and vertex order apart from required winding reversal.

### 3.10 Cross-object integrity

Extend existing reducer invariants:

- `remove_net` fails while any trace, via, zone intent, or region references it.
- `set_stackup` cannot remove a layer used by copper or intent.
- `set_outline` cannot become empty while copper or placements exist.
- `remove_zone_intent` fails while a region still references it.
- A client may first update a region’s `zone_intent_id` to null, then remove the zone in the same batch.
- Region/zone net-layer equality is a final-candidate invariant so coordinated updates are possible in one atomic batch.
- Placement moves, flips, unplacement, and asset migrations never move or delete authored copper; connectivity/checks are recomputed against the new pad locations.

### 3.11 Support-matrix safety

Do not enable these operation variants in `operation_support.rs` until:

- Real DRC exists.
- Pre/post diagnostics and strict-DRC are wired.
- Full connectivity and spatial tests pass.
- Dry-run and persistence atomicity pass.

Recognizing typed variants while still returning deferred-operation errors is acceptable during earlier implementation stages.

---

## 📐 4. Geometry and Overlap Engine

### 4.1 Bounded integer approach

Use a hybrid integer engine:

- Persisted and resolved authoritative geometry remains `i64` micrometres/millidegrees.
- Topology, intersections, exact contact, and metric comparisons use checked `i128`.
- Phase 4’s `1024`-units-per-micrometre grid is reused only for:
  - Arc flattening where a polygon backend is required.
  - Polygon offset/boolean operations.
  - Mask expansion.
  - Region-width morphology.
- Do not perform metric cross-product squaring on scaled coordinates.
- No `f32`/`f64` in geometry, DRC, connectivity, or observable output.

### 4.2 Overflow proof and policy

Given coordinate range `[-1_000_000_000, 1_000_000_000]`:

- Coordinate difference is at most `2_000_000_000`.
- Dot/cross products are bounded below `8 × 10^18`.
- Their squares fit within `i128`.
- Combined radius-plus-clearance comparisons fit within `i128` when formulas retain unscaled coordinates and rational half-widths.

Rules:

- Use `checked_add`, `checked_sub`, `checked_mul`, and checked negation.
- Translate pairwise calculations to a local origin before products.
- Cancel rational factors before multiplication where possible.
- Store half-widths as numerator/denominator 2; never truncate odd widths.
- Scaled-grid conversion is checked before passing to the polygon adapter.
- Any proven impossible overflow is an internal invariant failure.
- Geometry exceeding an explicit complexity or adapter-safe bound returns blocking `GEOMETRY_COMPLEXITY_LIMIT`, never wraps or approximates silently.

### 4.3 Required exact predicates

Implement and directly test:

#### Linear primitives

- Orientation/cross-product sign.
- Point equality.
- Point on closed segment.
- Segment/segment intersection:
  - Proper crossing.
  - Endpoint touch.
  - Collinear overlap.
  - Collinear single-point touch.
- Point/segment minimum squared distance.
- Segment/segment minimum distance and deterministic witness pair.

#### Circles, capsules, and strokes

- Point/circle classification.
- Segment/circle intersection.
- Circle/circle overlap/tangency.
- Segment/capsule overlap.
- Capsule/capsule overlap.
- Stroke/stroke contact using round caps and joins.
- Distance between stroked centerlines after subtracting radii.

#### Pads

- Segment/pad overlap and distance for:
  - Circle.
  - Oriented rectangle.
  - Round rectangle.
  - Oval/capsule.
  - Polygon with holes.
- Pad/pad overlap and distance for every shape pairing.
- Drill/pad containment and minimum annular distance.
- PTH per-layer shape overrides.

#### Arcs

- Directed-sweep membership.
- Point on directed arc.
- Line/arc intersection.
- Arc/arc intersection.
- Point/arc distance.
- Segment/arc distance.
- Arc-stroke contact with round endpoint disks.
- Arc extrema for exact bounds.

#### Rings and regions

- Point-in-ring returning `Outside | Boundary | Inside`.
- Point-in-region with hole handling.
- Segment/ring and segment/region intersection.
- Region/region contact, including boundary-only tangency.
- Region containment.
- Region/pad, region/trace, and region/via contact.
- Polygon subset and positive-area difference.

### 4.4 Closed-set and hole semantics

Connectivity uses closed conductive sets:

```text
connected := materials overlap or touch at one or more points
```

For a region:

```text
material :=
  inside-or-on outer ring
  AND not strictly inside any hole
```

Thus:

- A pad strictly inside a hole does not connect.
- A pad tangent to a hole boundary does connect to the region.
- A `1 um` gap does not connect.
- Exact external-boundary tangency connects.

DRC still reports different-net tangency as zero-clearance/short.

### 4.5 Arc flattening rule

Reuse Phase 4 exactly:

```text
grid                         = 1024 units / um
maximum sagitta              = 256 grid units = 0.25 um
maximum angular step         = 5000 mdeg
maximum segments per arc     = 65536
maximum derived vertices     = 1,000,000 per analysis request
```

- Persisted arcs remain authoritative and unchanged.
- Analytical predicates decide connectivity and threshold equality.
- Flattening is only an adapter representation.
- Preserve exact submitted start and end.
- Remove consecutive duplicate derived points.
- Use analytical arc extrema for bounds.
- Never let chord approximation decide a boundary-touch fixture.

### 4.6 Polygon adapter seam

`geometry/boolean.rs` is the only module allowed to import Clipper types.

Core-facing API:

```rust
pub enum BooleanOp {
    Union,
    Intersection,
    Difference,
    Xor,
}

pub fn boolean(
    op: BooleanOp,
    lhs: &[FixedPolygon],
    rhs: &[FixedPolygon],
) -> Result<Vec<FixedPolygon>, GeometryError>;

pub fn offset(
    polygons: &[FixedPolygon],
    delta_grid: i64,
    join: OffsetJoin,
) -> Result<Vec<FixedPolygon>, GeometryError>;

pub fn positive_area_intersection(
    lhs: &[FixedPolygon],
    rhs: &[FixedPolygon],
) -> Result<bool, GeometryError>;
```

Adapter rules:

- `FillRule::NonZero`.
- Canonical outer CCW and holes CW.
- Rotate generated rings to the lexicographically smallest vertex.
- Sort generated polygons by bounds, signed area, then vertex sequence.
- First run exact edge-contact predicates because polygon Boolean libraries may omit zero-area tangency.
- Never use Boolean output as authored copper.
- Never use `union` to create a zone fill.

### 4.7 Deterministic witnesses

Every contact/distance result carries:

```rust
pub struct Witness {
    pub a: Point,
    pub b: Point,
}
```

Tie-breaking:

1. Minimum exact distance.
2. Lexicographically smallest `a`.
3. Lexicographically smallest `b`.
4. Lowest primitive index.

Diagnostic location:

- Contact: lexicographically smallest contact point.
- Positive gap: midpoint of witness pair, rounded half-away from zero.
- Layer: the physical layer on which the comparison occurred.

---

## 🗂️ 5. Spatial Index

### 5.1 Choice: deterministic uniform grid

Use an in-house uniform grid instead of an R-tree.

Reasons:

- Only 2–4 copper layers.
- Cheap deterministic insertion/removal.
- Straightforward incremental updates.
- No dependency-defined iteration order.
- Exact predicates remain outside the index.
- Large-object fallback prevents long traces/regions from exploding cell count.

Constants:

```text
CELL_UM                    = 2_000
MAX_CELLS_PER_ENTRY        = 4_096
MAX_ENUMERATED_QUERY_CELLS = 65_536
```

### 5.2 Data structure

```rust
pub struct SpatialIndex {
    entries: BTreeMap<EntryKey, SpatialEntry>,
    layers: BTreeMap<PhysicalLayer, LayerGrid>,
}

pub struct LayerGrid {
    cells: BTreeMap<CellKey, BTreeSet<EntryKey>>,
    oversized: BTreeSet<EntryKey>,
}

pub struct EntryKey {
    object_ref: String,
    kind: SpatialKind,
    sub_index: u32,
    layer: PhysicalLayer,
}
```

- Negative coordinates use Euclidean floor division.
- Entries touching a cell boundary are inserted into both closed cells as needed.
- Objects spanning more than 4,096 cells go to that layer’s `oversized` set.
- Queries over more than 65,536 cells scan the layer’s entry bounds instead of enumerating empty cells.
- Query output is never truncated.

### 5.3 Indexed material/features

| Kind | Indexed layers |
|---|---|
| Conductive pad | Its resolved copper layers |
| Drill | Every stackup layer crossed by the physical hole |
| Trace | Stored copper layer |
| Via | Every expanded span layer |
| Region | Stored copper layer |
| Zone intent | Stored metadata layer |
| Outline | `Edge.Cuts` |
| Placement | Side’s `F.Fab` or `B.Fab` |
| Courtyard | `F.CrtYd` or `B.CrtYd` |
| Graphic | Resolved graphic layer |
| Mask opening | Internal DRC entry on F/B mask |
| Silk material | Internal DRC entry on F/B silk |

Zone-intent entries exist only for spatial/debug projection, not obstacle or connectivity queries.

### 5.4 Broad-phase consumption

For connectivity and DRC:

1. Expand a source bound by the maximum relevant rule distance.
2. Query matching layers and material kinds.
3. Remove self and impossible type pairs.
4. Sort candidates by:
   - Layer order.
   - `object_ref`.
   - Kind.
   - Sub-index.
5. Run exact narrow-phase predicates.
6. Deduplicate diagnostics or contacts by stable pair key.

Index iteration order must never leak into output.

### 5.5 `/spatial` semantics

Normalized query:

```json
{
  "bbox": {
    "min_x_um": 0,
    "min_y_um": 0,
    "max_x_um": 20000,
    "max_y_um": 12000
  },
  "layers": ["F.Cu", "B.Cu"],
  "kinds": ["pad", "trace", "via"],
  "include_geometry": true
}
```

Rules:

- `bbox` must have positive width and height.
- Layers must be non-empty and unique.
- Empty `kinds` means all kinds.
- Normalize layers into physical-layer order and kinds into enum order.
- Return an object when its **closed bounds** intersect the closed query box.
- This endpoint deliberately uses bounds intersection; exact shape intersection is not required.
- Deduplicate multi-layer objects.
- Sort objects by `(object_ref, kind)`.
- Return complete object-layer membership, not just the queried subset.
- `geometry` is null when `include_geometry=false`.

### 5.6 Kind-specific spatial geometry

When included:

| Kind | `geometry` object |
|---|---|
| Pad | `{center, copper:[{layer,shape,bounds}]}` |
| Drill | `{kind, center, diameter_um...}` or slot fields, plus `plated` |
| Trace | Exact persisted `{layer,width_um,start,path}` |
| Via | Exact persisted `{position,diameter_um,drill_um,span}` |
| Region | `{rings}` |
| Zone intent | `{boundary,clearance_um,priority,thermal}` |
| Outline | Exact `{id,kind,start,segments}` |
| Placement | Exact persisted placement |
| Courtyard | `{rings}` |
| Graphic | Fully resolved graphic |

Do not expose Clipper paths, flattened arcs, grid coordinates, or unioned material.

---

## 🔌 6. Connectivity Engine

### 6.1 Conductive node model

Create one union-find node for each:

- Conductive resolved pad object.
- Trace object.
- Via object.
- Conductive region object.

Do not create nodes for:

- NPTH pads/drills.
- Zone intents.
- Mask, paste, silk, courtyard, outline, or placement.
- Unplaced logical pins.

A PTH pad is one node with material on every span layer; its plated barrel inherently joins those layers. A via works the same way.

### 6.2 Intended net labels

- Trace/via/region label: stored `net_id`.
- Mapped pad label: the net containing its mapped logical pin.
- Conductive unmapped pad label: null.
- A mapped pin with no net/no-connect has no net label.
- Pin/pad number equality is never inferred.

### 6.3 Union algorithm

1. Resolve all placed footprint geometry and pin-pad mappings.
2. Build conductive nodes and per-layer subshapes.
3. Insert subshapes into the spatial index.
4. For each node in object-ref order:
   - Query same-layer bounds.
   - Examine only later entry keys to avoid duplicate pairs.
   - Run exact overlap/contact.
   - On contact, union nodes and record a deterministic contact witness.
5. PTH/via cross-layer connectivity already exists because each is one node.
6. Aggregate roots after all contacts.
7. Sort physical components by their smallest member object ref.
8. Assign board-global IDs `cc_0001`, `cc_0002`, and so on.

Matching net labels never cause union.

### 6.4 Required pair coverage

The narrow phase must cover all same-layer combinations:

- Pad/pad.
- Pad/trace.
- Pad/via annulus.
- Pad/region.
- Trace/trace.
- Trace/via annulus.
- Trace/region.
- Via/via annulus.
- Via/region.
- Region/region.

### 6.5 One-to-many pin mappings

For:

```text
pin 1 → pads A and B
```

- Pads A and B are separate conductive nodes.
- The mapping alone does not union them.
- Both are required physical endpoints.
- The same `PinRef` may appear in multiple disconnected component `pins` arrays.
- The pin appears once in `remaining_endpoints` if any mapped pad is unresolved, unplaced, or outside the selected anchor component.
- The net is complete only when both pads physically belong to the net’s single valid component.

### 6.6 Component response assembly

For a requested net, include every physical component containing:

- One of its required mapped pads, or
- A trace/via/region whose `net_id` is that net.

Each component contains sorted unique:

- `objects`: all physical members in that component, including foreign objects in a short.
- `pads`: conductive pad refs.
- `pins`: pin refs represented by at least one pad in the component.

Canonical pad refs follow the Phase 3 convention:

```text
{part_id}:pad:b64_{base64url_no_padding(pad_number UTF-8)}
```

### 6.7 Remaining endpoints

Choose the net’s anchor component as the component containing the lexicographically smallest required pad object ref.

A logical pin remains when:

- Its part is unplaced.
- Its selected footprint/pad cannot resolve.
- It maps to no conductive pad.
- Any of its mapped pads is outside the anchor component.

Sort remaining endpoints by `(part_id, pin_number)` and list each pin once.

If there is no resolved required pad, every net pin remains.

### 6.8 Exact completeness rule

A required net is complete iff all are true:

1. Every logical pin resolves through its package binding.
2. Every mapped conductive pad is placed and resolved.
3. Every required mapped pad belongs to one physical component.
4. Every authored trace, via, and region labelled with the net belongs to that same component.
5. That component contains no object labelled with another net.
6. No additional same-net physical component remains.

Consequences:

- A single-pin net can be physically complete while ERC still warns.
- An isolated same-net trace makes the net incomplete and dangling.
- Zone intent never changes completeness.
- A short always makes involved nets incomplete.

### 6.9 Shorts

A physical component is shorted when it contains at least two distinct non-null net labels.

Generate:

- One `ShortRecord` per physical component.
- Sorted `net_ids`.
- Sorted component objects.
- Sorted unique contact locations.

To handle a netless conductive object bridging two nets, replay sorted union contacts while maintaining the label set of each provisional root. Record the contact that first combines differing non-empty label sets.

Route diagnostic:

```text
code: CONNECTIVITY_SHORT
severity: error
```

### 6.10 Dangling copper

Generate `ROUTE_DANGLING_COPPER` warning for each same-net component that:

- Contains at least one trace, via, or region, and
- Contains no required pad for that net.

Unmapped footprint copper alone is not a required net and does not create an unrouted net, but it remains a DRC obstacle and may participate in a short.

### 6.11 Route section

Derive:

- `status = fail` when route errors such as shorts exist.
- Otherwise `incomplete` when any net fails the completeness rule.
- Otherwise `complete`.
- `unrouted_nets`: sorted incomplete net IDs.
- `disconnected_components`: net → effective count when count is at least 2.
  - Physical relevant components.
  - Plus unresolved logical endpoint pseudo-components.
- `airwires`: ratsnest count.
- `via_count`: number of authored vias.
- `total_trace_um`: sum line/arc centerline lengths once, rounded half-away only after fixed-point accumulation.

---

## 🕸️ 7. Ratsnest

### 7.1 Eligible components

Ratsnest connects only components containing required resolved pads.

- Dangling copper with no required pad gets a diagnostic but no invented airwire point.
- Unplaced endpoints remain in connectivity but cannot produce an airwire.
- Different-layer pads at the same XY may produce a zero-length airwire, correctly indicating a required layer bridge.

### 7.2 Deterministic minimum forest

For each incomplete net:

1. Group required pad centers by physical component.
2. For each component pair, choose the pad-center pair with minimum squared distance.
3. Tie-break by:
   - Lower component ID.
   - Higher component ID.
   - From pad object ref.
   - To pad object ref.
4. Run Kruskal over component-pair edges sorted by that key.
5. Emit exactly `component_count - 1` airwires for connected coordinate-bearing components.

Airwire orientation is from lower component key to higher.

`length_um` is Euclidean center distance rounded half-away to the nearest micrometre, subject to the Stage 0 range decision.

Sort output by:

```text
(net_id, from.x, from.y, to.x, to.y, length_um)
```

---

## 📏 8. Clearance Query and Candidate Checker

### 8.1 Clearance probe semantics

Point:

```json
{
  "kind": "point",
  "at": {"x_um": 10000, "y_um": 5000}
}
```

Path:

```json
{
  "kind": "path",
  "points": [
    {"x_um": 5000, "y_um": 7000},
    {"x_um": 15000, "y_um": 7000}
  ],
  "width_um": 200
}
```

- Path probes are line-only polylines with round caps and joins.
- `width_um=0` means an unthickened centerline.
- Arc proposals use candidate checking instead.
- Exact equality with required clearance is legal.
- Overlap/touch reports `actual_clearance_um=0`.
- A positive gap below 1 um may also floor to 0 while `overlap=false`.
- Legality uses exact geometry before floor rounding.

### 8.2 Clearance obstacles

On selected copper layers:

- Other-net and unassigned copper.
- Drill holes.
- Board outer/cutout edges.
- Same-net copper is excluded when `net_id` is supplied.
- Board edges and holes are never excluded by net.
- Zone intents are never obstacles.
- `ignore_objects` is applied explicitly after object resolution.

`nearest` tie-breaking:

```text
exact distance
object_ref
layer order
probe witness
obstacle witness
```

`collisions` contains every obstacle below requested clearance, sorted by `(object_ref,layer,point)`.

Unknown net/object references are semantic `422`, preventing typo-driven false safety.

### 8.3 Candidate structural semantics

Request:

```json
{
  "candidates": [
    {
      "id": "trace_candidate",
      "net_id": "net_signal",
      "layer": "F.Cu",
      "width_um": 200,
      "start": {"x_um": 5000, "y_um": 5000},
      "path": [
        {
          "kind": "line",
          "to": {"x_um": 15000, "y_um": 5000}
        }
      ]
    }
  ],
  "ignore_objects": [],
  "strict_rules": true
}
```

- Candidates are `Trace | Via | ConductiveRegion`; never zone intents.
- Candidate IDs must be unique.
- A candidate may reuse an existing ID only when that existing trace/via/region appears in `ignore_objects` and has matching kind.
- Ignore targets must be existing authored trace/via/region objects; pads and board edges cannot be temporarily deleted.
- The temporary state removes ignored objects and adds all candidates simultaneously.
- No revision, history, idempotency key, lease, or snapshot is written.

### 8.4 Candidate response semantics

- `collisions`: candidate-involving configured-clearance, edge, and hole violations.
- `diagnostics`: only diagnostics introduced or changed by candidate/ignored objects; pre-existing unrelated errors are excluded.
- Same-net contact is legal and may join components.
- Candidates interact with one another.
- `legal=false` when:
  - A collision exists.
  - A short is introduced.
  - `strict_rules=true` and any candidate-caused error-level DRC exists.
- With `strict_rules=false`, dimensional errors such as undersized trace/via/region are returned but do not alone make `legal=false`.

### 8.5 Connectivity delta

Compute from member relationships:

- For each post-state component receiving surviving members from two or more pre-state components, append those sorted pre-component IDs to `joined`.
- For each pre-state component whose surviving members reach two or more post-state components, append those sorted post-component IDs to `split`.
- Adding a candidate can join.
- Ignoring/replacing an object can split.
- Numeric component renumbering alone is not a join/split.
- Sort inner arrays, deduplicate, then sort outer arrays lexicographically.

---

## 🧪 9. DRC Engine

### 9.1 Effective rules

```text
required track width =
  max(global min_track_width, net-class track_width)

required inter-net clearance =
  max(global min_clearance,
      class-A clearance if any,
      class-B clearance if any)

required via diameter =
  max(global via min_diameter,
      net-class via_diameter)

required via drill =
  max(global via min_drill,
      global PTH drill minimum,
      net-class via_drill)
```

Region width uses global `min_region_width_um`.

Zone-intent `clearance_um` does not override or reserve DRC clearance.

### 9.2 Required codes

| Code | Objects/rule |
|---|---|
| `DRC_TRACK_WIDTH` | Trace below effective width |
| `DRC_REGION_WIDTH` | Region contains feature/neck below minimum |
| `DRC_CLEARANCE` | Different/unassigned copper below effective clearance |
| `DRC_COPPER_OUTSIDE_BOARD` | Copper leaves board material or enters cutout |
| `DRC_EDGE_CLEARANCE` | In-board copper is too close to outer/cutout edge |
| `DRC_VIA_DIAMETER` | Via diameter below effective minimum |
| `DRC_VIA_DRILL` | Via drill below effective minimum |
| `DRC_VIA_ANNULAR_RING` | Via annular ring below minimum |
| `DRC_PTH_ANNULAR_RING` | PTH pad annular copper below minimum on any layer |
| `DRC_PTH_DRILL` | PTH pad drill below minimum |
| `DRC_NPTH_DRILL` | NPTH drill below minimum |
| `DRC_SLOT_WIDTH` | PTH/NPTH slot width below minimum |
| `DRC_HOLE_TO_HOLE` | Physical holes below spacing |
| `DRC_COPPER_TO_HOLE` | Non-owning copper below hole spacing |
| `DRC_HOLE_OUTSIDE_BOARD` | Hole leaves board material or enters cutout improperly |
| `DRC_HOLE_TO_EDGE` | Hole below edge spacing |
| `DRC_MASK_EXPANSION` | Existing mask opening expands less than minimum |
| `DRC_MASK_SLIVER` | Positive mask sliver below minimum |
| `DRC_SILK_WIDTH` | Silk stroke below minimum |
| `DRC_SILK_TO_MASK` | Silk material too close to mask opening |

All are error-level DRC diagnostics in v1.

### 9.3 Copper clearance

- Compare pad apertures, traces, via annuli, and regions on the same layer.
- Same non-null net is exempt.
- Null-net copper is an obstacle to assigned and other null-net objects.
- Different-net touch/overlap is always illegal even if configured clearance is zero.
- Aggregate multiple primitive contacts into one diagnostic per unordered object pair and layer.
- Required distance is the effective pair clearance.
- Actual distance is conservatively floored for output.

### 9.4 Edge clearance

Board material is:

```text
outer contour minus cutouts
```

For every copper subshape and drill:

- First prove containment.
- Outside/intersecting void produces the corresponding outside-board code.
- Otherwise measure minimum distance to outer/cutout boundary.
- Curved outline arcs use analytical predicates, not flattening alone.

### 9.5 Annular ring

Via:

```text
actual ring = (diameter - drill) / 2
```

PTH pad:

- Drill must be contained in every copper aperture in its span.
- Measure exact minimum drill-boundary to pad-boundary distance.
- Evaluate per layer because shape overrides may differ.
- Emit one diagnostic per pad/layer that fails.

### 9.6 Drill rules

- Round drill size is diameter.
- Slot size for minimum drill/slot rules is slot width.
- Hole-to-hole checks every footprint drill and via drill, regardless of plating.
- Copper-to-hole excludes only the hole’s owning via annulus or owning PTH pad aperture.
- Other same-net copper is still checked because drilling removes material.
- NPTH never becomes conductive.

### 9.7 Region width

Use deterministic morphological screening through `geometry/boolean.rs`:

1. Scale region rings to the Phase 4 integer grid.
2. Inward-offset by approximately half the required width.
3. Outward-offset the surviving core by the same amount.
4. Difference authored material from reconstructed material.
5. Any lost positive-area feature is a candidate width violation.
6. Exact boundary-distance fallback resolves equality/sub-grid ambiguity.

Required-width equality is legal. Pin axis-aligned, diagonal, acute-tip, narrow-neck, island, and hole-channel vectors.

This operation is validation only; it never replaces stored rings.

### 9.8 Mask rules

For each resolved pad mask opening:

- Compare corresponding copper aperture to mask opening.
- Compute minimum signed expansion.
- Require `actual >= min_expansion_um`.
- No mask opening means intentional tenting and is not an expansion violation.

Mask sliver:

- Compare distinct openings on the same mask layer.
- A positive material gap below `min_sliver_um` fails.
- Touching/overlapping openings merge and do not create a zero-width sliver diagnostic.

### 9.9 Silk rules

- Line/arc/unfilled polygon/rect/circle and text strokes check width.
- Filled shapes have no stroke-width check.
- Compare silk material to mask openings on the same side.
- Text uses the deterministic Phase 4 resolved text envelope; no system font metrics.
- Record that conservative text-envelope behavior in fixture expectations.

### 9.10 Diagnostic structure

Use the Phase 3 identity algorithm unchanged:

```text
identity = {
  code,
  sorted unique objects,
  location,
  sorted measurements
}

id = "diag_" + full lowercase SHA-256(RFC8785(identity))
```

- Human message excluded from identity.
- Measurements use stable names such as `actual_um`, `required_um`, `component_count`.
- Diagnostics sort by ID.
- Pair object refs sort before hashing.
- Location follows §4.7.
- Every emitted diagnostic validates against `Diagnostic`.

### 9.11 Strict DRC

Commit and dry-run pipeline:

1. Restore base snapshot and exact asset catalog.
2. Evaluate pre-state checks.
3. Reduce into private candidate state.
4. Validate candidate snapshot and final invariants.
5. Evaluate post-state checks.
6. Compute full diagnostic delta by ID.
7. Extract post-state DRC errors whose IDs were not pre-state DRC-error IDs.
8. If `strict_drc=true` and that set is non-empty:
   - Return `422 SEMANTIC_INVALID`.
   - Path is `/strict_drc`.
   - `error.diagnostics` is the sorted newly introduced DRC errors.
   - Commit nothing.
9. Existing DRC errors do not block neutral or corrective edits.
10. ERC, placement, route-open, dangling, and fab diagnostics never trigger this gate.
11. Warnings never trigger it.
12. Idempotent replay returns its stored result without re-running admission.

Add a typed persistence error:

```rust
PersistenceError::StrictDrcRejected {
    diagnostics: Vec<Diagnostic>,
}
```

---

## ♻️ 10. Recompute and Incremental Strategy

### 10.1 Full oracle

Always retain:

```rust
pub fn analyze_full(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> Result<AnalysisState, AnalysisError>;
```

It builds:

- Resolved footprint geometry.
- Spatial index.
- Physical connectivity.
- Per-net responses.
- Ratsnest.
- DRC.
- Route summary.

It is the correctness oracle for replay, reads, tests, and cache misses.

### 10.2 ChangeSet extension

Record sorted sets and flags for:

```text
added/updated/removed traces
added/updated/removed vias
added/updated/removed zone intents
added/updated/removed regions
geometry-affected parts
affected nets
affected net classes
outline changed
stackup changed
rules changed
bindings/assets changed
```

For removals and updates, retain old and new bounds in the analysis delta, not the persisted snapshot.

### 10.3 Incremental post-state analysis

- Spatial grid removes old entries and inserts new entries.
- Single-object DRC reruns for dirty objects.
- Pair DRC removes diagnostics involving dirty objects, queries expanded old/new bounds, and reruns exact pairs.
- Moving/flipping/migrating a part dirties its pads, drills, masks, silk, and nearby neighbors.
- Rules, stackup, outline, or global net-class changes force the relevant full subsystem recompute.
- Zone-intent-only changes update spatial/projection entries but do not dirty connectivity/DRC.
- Any conductive change rebuilds union-find connectivity in full for Phase 5; deletion-capable incremental connectivity is deferred.
- Ratsnest rebuilds only affected nets when possible.
- `analyze_incremental` and `analyze_full` must produce byte-identical observable results.

No persistent analysis tables or SQLite migration are introduced.

---

## 🟨 11. Zone Intent Versus Explicit Region

DESIGN.md §4.5 is decisive:

### Zone intent

- Metadata only.
- Appears in project/copper reads.
- Appears in spatial results.
- May appear as a dashed non-conductive board-SVG overlay.
- Carries client guidance: net, layer, boundary, clearance, priority, thermal policy.
- Never enters union-find.
- Never closes an airwire.
- Never appears in Gerber copper later.
- Never creates DRC clearance reservation.
- Never clips, offsets, fills, or changes another object.
- Priority and thermal fields are inert metadata until a client uses them to author final geometry.

### Conductive region

- Final authored copper.
- Participates in spatial queries, exact overlap, connectivity, shorts, DRC, rendering, and future export.
- May exist with `zone_intent_id=null`.
- A linked zone is provenance plus net/layer consistency only.
- No requirement is invented that a linked region lie inside the zone boundary.
- `zone_connect` and thermal metadata do not create spokes. Physical polygon contact alone decides connectivity.
- If a pad has `zone_connect:"none"` but an authored region physically overlaps it, they still connect; the client must author a gap if isolation is intended.

---

## 🌐 12. API and Persistence

### 12.1 Activated routes

| Method | Route | Schema |
|---|---|---|
| `GET` | `/projects/:id/copper` | `CopperResponse` |
| `GET` | `/projects/:id/nets/:netId/connectivity` | `ConnectivityResponse` |
| `GET` | `/projects/:id/ratsnest` | `RatsnestResponse` |
| `GET` | `/projects/:id/checks` | Extended `ChecksEnvelope` |
| `GET` | `/projects/:id/spatial?...` | `SpatialResponse` |
| `GET` | `/projects/:id/clearance?...` | `ClearanceResponse` |
| `POST` | `/projects/:id/copper/candidates/check` | `CandidateCheckResponse` |

### 12.2 Query/error behavior

- Malformed/missing/duplicate lexical parameters: `422 SCHEMA_INVALID`.
- Normalized query fails schema/invariants: `422 SEMANTIC_INVALID`.
- Unknown project: `404 NOT_FOUND`.
- Unknown net ID in connectivity: `404 NOT_FOUND`.
- Unknown ignore-object reference: `422 SEMANTIC_INVALID`.
- Every JSON response is validated and canonicalized before returning.
- Repository/analysis work stays inside existing `spawn_blocking` handling.

### 12.3 Persistence

- No migration.
- Copper operations are stored in the append-only log exactly like prior operations.
- Candidate and GET queries write nothing.
- Commit stores the complete diagnostic delta.
- Restart/genesis replay must reproduce:
  - Snapshot.
  - Checks.
  - Connectivity.
  - Ratsnest.
  - Spatial responses.
  - Board SVG.
- Missing/digest-mismatched stored assets remain internal corruption, not client `422`.

### 12.4 Board SVG

Extend board rendering with deterministic groups:

```text
layer group
  regions, sorted by ID
  traces, sorted by ID
  pad copper, sorted by object ref
  via annuli, sorted by ID
  zone intent overlay, sorted by ID
```

- Trace paths preserve line/arc primitives and use round cap/join.
- Regions use polygon paths with explicit holes and `fill-rule="evenodd"`.
- Via annuli render on every span layer.
- Zone intents use dashed outline, no fill, and `data-conductive="false"`.
- IDs use the existing base64url DOM token convention.
- No zone fill is generated.

---

## 🧬 13. Conformance Harness Extension

### 13.1 Frozen v1 target

After Stage 0 repair, enable `connectivity` in the main target and require:

```text
normalize_angle
transform_geometry
resolve_layers
resolve_binding
resolve_footprint
normalize_outline
connectivity
```

Do not add DRC/spatial/candidate capabilities to the frozen capability enum.

### 13.2 Private Phase 5 capabilities

```rust
enum Phase5Capability {
    CopperOperations,
    GeometryOverlap,
    SpatialQuery,
    ClearanceQuery,
    Connectivity,
    Ratsnest,
    Drc,
    CandidateCheck,
    ZoneRegionSemantics,
}
```

### 13.3 Required fixture catalog

```text
fixtures/phase5/
├── manifest.json
├── copper/
│   ├── trace-line-arc.case.json
│   ├── trace-update-remove.case.json
│   ├── via-through-four-layer.case.json
│   ├── region-with-hole.case.json
│   ├── reject-zero-line.case.json
│   ├── reject-arc-radius.case.json
│   ├── reject-duplicate-copper-id.case.json
│   └── reject-missing-net-layer.case.json
├── geometry/
│   ├── boundary-touch.case.json
│   ├── one-um-gap.case.json
│   ├── collinear-overlap.case.json
│   ├── arc-tangent.case.json
│   ├── arc-major-sweep.case.json
│   ├── segment-pad-all-shapes.case.json
│   ├── pad-pad-all-shapes.case.json
│   └── region-hole-boundary.case.json
├── spatial/
│   ├── bbox-boundary-touch.case.json
│   ├── layer-filter.case.json
│   ├── kind-filter.case.json
│   ├── include-geometry.case.json
│   ├── oversized-entry.case.json
│   └── deterministic-order.case.json
├── clearance/
│   ├── point-nearest.case.json
│   ├── path-nearest.case.json
│   ├── exact-equality-legal.case.json
│   ├── one-um-violation.case.json
│   ├── same-net-excluded.case.json
│   ├── hole-obstacle.case.json
│   ├── edge-obstacle.case.json
│   └── deterministic-tie.case.json
├── connectivity/
│   ├── trace-pad-chain.case.json
│   ├── open-net.case.json
│   ├── short-different-nets.case.json
│   ├── dangling-trace.case.json
│   ├── cross-layer-no-via.case.json
│   ├── via-two-layer.case.json
│   ├── via-three-layer.case.json
│   ├── via-four-layer.case.json
│   ├── pth-barrel.case.json
│   ├── npth-no-bridge.case.json
│   ├── one-to-many-split.case.json
│   ├── one-to-many-connected.case.json
│   ├── zone-intent-only.case.json
│   ├── region-connects.case.json
│   └── region-hole-excludes.case.json
├── ratsnest/
│   ├── two-components.case.json
│   ├── mst-three-components.case.json
│   ├── equal-distance-tie.case.json
│   ├── zero-length-layer-gap.case.json
│   └── dangling-no-airwire.case.json
├── drc/
│   ├── track-width.case.json
│   ├── region-width.case.json
│   ├── copper-clearance.case.json
│   ├── edge-clearance.case.json
│   ├── via-diameter.case.json
│   ├── via-drill.case.json
│   ├── via-annular.case.json
│   ├── pth-annular.case.json
│   ├── pth-drill.case.json
│   ├── npth-drill.case.json
│   ├── slot-width.case.json
│   ├── hole-hole.case.json
│   ├── copper-hole.case.json
│   ├── hole-edge.case.json
│   ├── mask-expansion.case.json
│   ├── mask-sliver.case.json
│   ├── silk-width.case.json
│   ├── silk-mask.case.json
│   ├── class-clearance-max.case.json
│   └── same-net-clearance-exempt.case.json
├── candidates/
│   ├── legal-join.case.json
│   ├── collision.case.json
│   ├── strict-width.case.json
│   ├── nonstrict-width.case.json
│   ├── replace-with-ignore.case.json
│   ├── split-with-ignore.case.json
│   ├── candidates-collide.case.json
│   └── no-persistence.case.json
└── zones/
    ├── intent-never-connects.case.json
    ├── intent-no-clearance-reservation.case.json
    ├── authored-region-connects.case.json
    ├── linked-net-mismatch-reject.case.json
    ├── linked-layer-mismatch-reject.case.json
    ├── unlink-before-remove.case.json
    └── thermal-priority-inert.case.json
```

### 13.4 Mutation sentinels

| Mutant | Must be killed by |
|---|---|
| AABB overlap treated as connectivity | Region-hole and pad-shape fixtures |
| Use `<` instead of `<=` for contact | Boundary-touch |
| Treat `1 um` gap as contact | One-um-gap |
| Same `net_id` unions separated objects | Same-net-separated/open |
| Different layers connect at same XY | Cross-layer-no-via |
| Via connects only F/B, not inner layers | Three/four-layer via |
| NPTH creates connectivity | NPTH-no-bridge |
| 1:many mapping implicitly unions pads | One-to-many-split |
| Ignore region holes | Region-hole-excludes |
| Treat zone intent as copper | Intent-never-connects |
| Reserve zone boundary clearance | Intent-no-clearance-reservation |
| Auto-generate region from intent | Intent-only fixture |
| Use minimum instead of maximum class clearance | Class-clearance-max |
| Same-net copper receives clearance error | Same-net-clearance-exempt |
| Arc flattening misses exact tangent | Arc-tangent |
| Broad phase output order affects diagnostics | Deterministic-order |
| Component numbering uses union order | Connectivity shuffled-input run |
| Ratsnest uses nearest-neighbor rather than MST | MST-three-components |
| `strict_drc` rejects existing errors | Strict corrective test |
| `strict_drc` ignores new error | Strict-width/clearance test |
| Candidate persists state | No-persistence |
| Ignore list affects collision but not connectivity | Split-with-ignore |
| Region width validates only bbox | Narrow-neck fixture |
| Mask overlap reported as zero sliver | Mask-sliver merged-opening case |

Every sentinel identifies the first mismatching fixture and JSON Pointer.

---

## 🛠️ 14. Worker/Reviewer Execution Order

### Stage 0 — Baseline and contract gate

**DeepSeek**

- Rebase onto completed Phase 4.
- Run Phase 1–4 chains unchanged.
- Record all §0 discrepancies.
- Do not write Phase 5 production code.

**Kimi**

- Confirm Phase 3/4 implementation exists and is committed.
- Approve fixture/OpenAPI/range resolutions.
- Freeze the repaired baseline.

### Stage 1 — Typed wire model and structural copper

**DeepSeek**

- Add exact DTOs and validators.
- Replace remaining `Value` placeholders.
- Implement normalization and copper reducer operations.
- Keep support matrix deferred.

**Kimi**

- Compare every field, required/null shape, and enum to frozen schemas.
- Review preconditions, no-cascade behavior, pointers, and sorting.
- Verify no DRC rule is incorrectly structural.

### Stage 2 — Geometry predicates and Boolean seam

**DeepSeek**

- Implement exact primitives, witnesses, strokes, regions, arcs, and adapter.
- Add overflow/complexity tests.

**Kimi**

- Independently verify tangency, one-micrometre gap, odd widths, major arcs, and holes.
- Audit all scaled/unscaled boundaries.
- Reject floating geometry or adapter-type leakage.

### Stage 3 — Spatial index and queries

**DeepSeek**

- Build uniform grid and oversized fallback.
- Implement normalized spatial/clearance queries.

**Kimi**

- Compare indexed results with brute force.
- Test negative coordinates, boundary cells, huge bounds, filters, and ordering.
- Verify zones are spatial but not obstacles.

### Stage 4 — Connectivity and ratsnest

**DeepSeek**

- Implement union-find, labels, shorts, opens, dangling copper, completeness, and MST ratsnest.

**Kimi**

- Recalculate all legacy connectivity fixtures.
- Verify PTH/via spans and 1:many semantics.
- Shuffle input arrays and require identical output.
- Verify component IDs do not depend on union order.

### Stage 5 — DRC and strict admission

**DeepSeek**

- Implement every rule/code.
- Wire diagnostics into checks and operation deltas.
- Implement full/incremental comparison.
- Wire `strict_drc`.

**Kimi**

- Require one positive and one boundary-case fixture per rule.
- Verify effective class maxima.
- Verify existing-error, corrective, dry-run, and atomic-rejection behavior.

### Stage 6 — Regions, candidate checker, API, SVG

**DeepSeek**

- Implement candidate temporary state and connectivity delta.
- Activate all copper operations and routes.
- Extend board SVG.
- Confirm intent is inert.

**Kimi**

- Verify no hidden write path.
- Verify candidates and zones cannot generate copper.
- Compare API responses to schemas.
- Parse SVG and verify holes/layer groups.

### Stage 7 — Conformance, replay, mutation, CI

**DeepSeek**

- Add private suite and all mutants.
- Add `phase5.yml`.
- Run Cargo/curl chains repeatedly.

**Kimi**

- Kill every named mutant.
- Verify restart and genesis replay.
- Reject ignored tests, output blessing, flaky order, or contract drift.

---

## ✅ 15. Acceptance Criteria

Phase 5 is complete only when:

1. Phase 1–4 remain green.
2. Stage 0 discrepancies have approved resolutions.
3. All twelve copper operations are typed, enabled, atomic, and replayable.
4. IDs are unique across all copper collections.
5. Trace line/arc paths and round cap/join semantics are exact.
6. Via span expands through every actual stackup layer.
7. Region rings and holes validate and normalize correctly.
8. Zone intent remains non-conductive metadata.
9. No zone-fill, thermal-spoke, or priority engine exists.
10. Every required geometry pair has exact closed-set predicates.
11. Tangency connects; a `1 um` gap does not.
12. Arithmetic is checked and deterministic.
13. Spatial-index results equal brute-force results.
14. Spatial/candidate/clearance output ordering is deterministic.
15. 1:many pads are separate required endpoints.
16. PTH/via barrels connect physical layers; NPTH never does.
17. Every required net satisfies the exact one-component rule.
18. Open, short, and dangling states are represented.
19. Ratsnest is a deterministic minimum inter-component forest.
20. Every frozen rule section produces structured DRC diagnostics.
21. Diagnostics have stable IDs, refs, measurements, and coordinates.
22. Same-net copper is clearance-exempt; different-net touch is illegal.
23. Region holes affect connectivity and DRC.
24. Zone boundaries reserve no clearance.
25. Candidate checking is read-only and evaluates simultaneous candidates.
26. Candidate ignore/replacement can report joins and splits.
27. `strict_drc=false` commits ordinary violations.
28. `strict_drc=true` rejects only newly introduced DRC errors.
29. Existing DRC errors do not block corrective or neutral edits.
30. Dry-run uses identical structural, analysis, and strict rules but writes nothing.
31. Full and incremental analysis are byte-identical.
32. Restart/genesis replay reproduces snapshot, checks, connectivity, ratsnest, and SVG.
33. Every JSON response validates against its frozen schema.
34. Frozen/private conformance suites pass.
35. Every Phase 5 mutant is killed.
36. No exporter, browser, autorouter, automatic fill, KiCad, or golden-specific code is introduced.

---

## 🧪 16. Exact Cargo Acceptance Chain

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

cargo test --locked --workspace --doc

cargo test --locked -p okpcb-contracts --test copper_wire_roundtrip
cargo test --locked -p okpcb-contracts --test routing_query_wire
cargo test --locked -p okpcb-contracts --test connectivity_wire
cargo test --locked -p okpcb-contracts --test phase5_operation_wire

cargo test --locked -p okpcb-core --test copper_reducer_phase5
cargo test --locked -p okpcb-core --test copper_batch_atomicity
cargo test --locked -p okpcb-core --test overlap_predicates
cargo test --locked -p okpcb-core --test arc_overlap_phase5
cargo test --locked -p okpcb-core --test region_holes
cargo test --locked -p okpcb-core --test spatial_index
cargo test --locked -p okpcb-core --test spatial_vs_bruteforce
cargo test --locked -p okpcb-core --test clearance_queries
cargo test --locked -p okpcb-core --test connectivity_phase5
cargo test --locked -p okpcb-core --test connectivity_one_to_many
cargo test --locked -p okpcb-core --test ratsnest_phase5
cargo test --locked -p okpcb-core --test drc_phase5
cargo test --locked -p okpcb-core --test strict_drc_phase5
cargo test --locked -p okpcb-core --test candidate_checks
cargo test --locked -p okpcb-core --test zone_region_semantics
cargo test --locked -p okpcb-core --test incremental_analysis_oracle

cargo test --locked -p okpcb-persistence --test phase5_replay
cargo test --locked -p okpcb-persistence --test strict_drc_atomicity

cargo test --locked -p okpcb-projections --test board_copper_svg
cargo test --locked -p okpcb-projections --test board_region_svg

cargo test --locked -p okpcb-api --test api_copper
cargo test --locked -p okpcb-api --test api_connectivity
cargo test --locked -p okpcb-api --test api_ratsnest
cargo test --locked -p okpcb-api --test api_spatial
cargo test --locked -p okpcb-api --test api_clearance
cargo test --locked -p okpcb-api --test api_candidates
cargo test --locked -p okpcb-api --test api_strict_drc

cargo test --locked -p okpcb-conformance --test phase5_conformance
cargo test --locked -p okpcb-conformance --test phase5_mutation_sentinels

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
  --require-capability resolve_binding \
  --require-capability resolve_footprint \
  --require-capability normalize_outline \
  --require-capability connectivity

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-phase3-conformance \
  -- run \
  --target phase3 \
  --fixtures fixtures/phase3 \
  --require erc \
  --require wiring_svg

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-phase4-conformance \
  -- run \
  --target phase4 \
  --fixtures fixtures/phase4 \
  --require footprint_geometry \
  --require outline_geometry \
  --require board_operations \
  --require placement_checks \
  --require board_svg

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-phase5-conformance \
  -- validate \
  --fixtures fixtures/phase5

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-phase5-conformance \
  -- self-test \
  --fixtures fixtures/phase5

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-phase5-conformance \
  -- run \
  --target phase5 \
  --fixtures fixtures/phase5 \
  --require copper_operations \
  --require geometry_overlap \
  --require spatial_query \
  --require clearance_query \
  --require connectivity \
  --require ratsnest \
  --require drc \
  --require candidate_check \
  --require zone_region_semantics

# Repeat determinism-sensitive suites.
cargo test --locked -p okpcb-core --test spatial_vs_bruteforce
cargo test --locked -p okpcb-core --test connectivity_phase5
cargo test --locked -p okpcb-core --test incremental_analysis_oracle
cargo test --locked -p okpcb-persistence --test phase5_replay
cargo test --locked -p okpcb-conformance --test phase5_mutation_sentinels

# Phase 5 implementation commits must not alter the approved baseline.
git diff --exit-code -- spec/v1 fixtures/v1 golden
```

---

## 🌐 17. Exact Curl Smoke Chain

The committed Phase 5 data files must contain real immutable-asset digests and the following state:

- Setup: four-layer board, complete rules, two signal parts plus two plane-test parts.
- Revision 1: board/circuit/placements.
- Revision 2: F/B signal traces, through via, and a plane zone intent without a region.
- Revision 3: explicit region connecting the plane-test pads.
- Strict-short request introduces a new cross-net clearance/short error.
- Nonstrict request commits the same violation.

```sh
set -euo pipefail

RUN_DIR="$(mktemp -d)"
DB_PATH="${RUN_DIR}/okpcb.sqlite"
PORT=38128
BASE="http://127.0.0.1:${PORT}/api/v1"
DATA="crates/api/tests/data/phase5"
SERVER_PID=""

cleanup() {
  if [ -n "${SERVER_PID}" ]; then
    kill "${SERVER_PID}" 2>/dev/null || true
    wait "${SERVER_PID}" 2>/dev/null || true
  fi
  rm -rf "${RUN_DIR}"
}
trap cleanup EXIT

cargo build --locked -p okpcb-api --bin okpcb-server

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

test "$(
  curl -sS -o "${RUN_DIR}/footprint.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/footprint-routing-demo-v1.json" \
    "${BASE}/footprints"
)" = "201"

test "$(
  curl -sS -o "${RUN_DIR}/part-type.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/part-type-routing-demo-v1.json" \
    "${BASE}/part-types"
)" = "201"

test "$(
  curl -sS -o "${RUN_DIR}/project.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    -d '{"name":"Phase 5 routing smoke"}' \
    "${BASE}/projects"
)" = "201"

PROJECT_ID="$(
  python3 -c \
    'import json,sys; print(json.load(sys.stdin)["id"])' \
    <"${RUN_DIR}/project.json"
)"

test "$(
  curl -sS -o "${RUN_DIR}/setup-result.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/smoke-setup-ops.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)" = "200"

test "$(
  curl -sS -o "${RUN_DIR}/route-result.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/smoke-route-zone-ops.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)" = "200"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/nets/net_signal/connectivity" \
  >"${RUN_DIR}/signal-connectivity.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/nets/net_plane/connectivity" \
  >"${RUN_DIR}/plane-before.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/ratsnest" \
  >"${RUN_DIR}/ratsnest-before.json"

python3 - \
  "${RUN_DIR}/signal-connectivity.json" \
  "${RUN_DIR}/plane-before.json" \
  "${RUN_DIR}/ratsnest-before.json" <<'PY'
import json, sys

signal = json.load(open(sys.argv[1]))
plane = json.load(open(sys.argv[2]))
rats = json.load(open(sys.argv[3]))

assert signal["complete"] is True
assert any("via_signal_1" in c["objects"] for c in signal["components"])

assert plane["complete"] is False
assert all(
    "zone_plane_f" not in c["objects"]
    for c in plane["components"]
)

assert any(a["net_id"] == "net_plane" for a in rats["airwires"])
PY

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/copper" \
  >"${RUN_DIR}/copper-before.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/spatial?bbox=0,0,20000,12000&layers=F.Cu,B.Cu&kinds=pad,trace,via,zone_intent&include_geometry=true" \
  >"${RUN_DIR}/spatial.json"

python3 - "${RUN_DIR}/spatial.json" <<'PY'
import json, sys
v = json.load(open(sys.argv[1]))
refs = [x["object_ref"] for x in v["objects"]]
assert refs == sorted(refs)
assert any(x["kind"] == "zone_intent" for x in v["objects"])
assert all(x["geometry"] is not None for x in v["objects"])
PY

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/clearance?path=5000,7000,15000,7000&width_um=200&layers=F.Cu&required_clearance_um=200&net_id=net_signal" \
  >"${RUN_DIR}/clearance.json"

python3 - "${RUN_DIR}/clearance.json" <<'PY'
import json, sys
v = json.load(open(sys.argv[1]))
assert v["project_id"]
assert v["required_clearance_um"] == 200
PY

curl -sS \
  -X POST \
  -H 'Content-Type: application/json' \
  --data-binary "@${DATA}/smoke-candidate.json" \
  "${BASE}/projects/${PROJECT_ID}/copper/candidates/check" \
  >"${RUN_DIR}/candidate.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}" \
  >"${RUN_DIR}/after-candidate-project.json"

python3 - \
  "${RUN_DIR}/candidate.json" \
  "${RUN_DIR}/after-candidate-project.json" <<'PY'
import json, sys
candidate = json.load(open(sys.argv[1]))
project = json.load(open(sys.argv[2]))

assert candidate["legal"] is False
assert candidate["collisions"]
assert project["revision"] == 2
PY

test "$(
  curl -sS -o "${RUN_DIR}/region-result.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/smoke-add-region-ops.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)" = "200"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/nets/net_plane/connectivity" \
  >"${RUN_DIR}/plane-after.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/ratsnest" \
  >"${RUN_DIR}/ratsnest-after.json"

python3 - \
  "${RUN_DIR}/plane-after.json" \
  "${RUN_DIR}/ratsnest-after.json" <<'PY'
import json, sys

plane = json.load(open(sys.argv[1]))
rats = json.load(open(sys.argv[2]))

assert plane["complete"] is True
assert any("region_plane_f" in c["objects"] for c in plane["components"])
assert all(
    "zone_plane_f" not in c["objects"]
    for c in plane["components"]
)
assert all(a["net_id"] != "net_plane" for a in rats["airwires"])
PY

test "$(
  curl -sS -o "${RUN_DIR}/strict-response.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/smoke-strict-short-ops.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)" = "422"

python3 - "${RUN_DIR}/strict-response.json" <<'PY'
import json, sys
v = json.load(open(sys.argv[1]))
assert v["error"]["code"] == "SEMANTIC_INVALID"
assert v["error"]["path"] == "/strict_drc"
assert any(
    d["code"] in {"DRC_CLEARANCE", "DRC_COPPER_OUTSIDE_BOARD"}
    for d in v["error"]["diagnostics"]
)
PY

curl -sS \
  "${BASE}/projects/${PROJECT_ID}" \
  >"${RUN_DIR}/after-strict-project.json"

python3 - "${RUN_DIR}/after-strict-project.json" <<'PY'
import json, sys
assert json.load(open(sys.argv[1]))["revision"] == 3
PY

test "$(
  curl -sS -o "${RUN_DIR}/nonstrict-result.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/smoke-nonstrict-short-ops.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)" = "200"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/checks" \
  >"${RUN_DIR}/checks-before-restart.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/copper" \
  >"${RUN_DIR}/copper-before-restart.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/ratsnest" \
  >"${RUN_DIR}/ratsnest-before-restart.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/render/board.svg" \
  >"${RUN_DIR}/board-before-restart.svg"

python3 - \
  "${RUN_DIR}/nonstrict-result.json" \
  "${RUN_DIR}/checks-before-restart.json" <<'PY'
import json, sys

result = json.load(open(sys.argv[1]))
checks = json.load(open(sys.argv[2]))

assert result["revision"] == 4
assert any(d["code"] == "DRC_CLEARANCE"
           for d in result["diagnostic_delta"]["added"])
assert checks["drc"]["status"] == "fail"
assert checks["route"]["status"] == "fail"
assert any(d["code"] == "CONNECTIVITY_SHORT"
           for d in checks["route"]["errors"])
PY

kill "${SERVER_PID}"
wait "${SERVER_PID}" || true
SERVER_PID=""
start_server

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/checks" \
  >"${RUN_DIR}/checks-after-restart.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/copper" \
  >"${RUN_DIR}/copper-after-restart.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/ratsnest" \
  >"${RUN_DIR}/ratsnest-after-restart.json"

curl -sS \
  "${BASE}/projects/${PROJECT_ID}/render/board.svg" \
  >"${RUN_DIR}/board-after-restart.svg"

cmp "${RUN_DIR}/checks-before-restart.json" \
    "${RUN_DIR}/checks-after-restart.json"

cmp "${RUN_DIR}/copper-before-restart.json" \
    "${RUN_DIR}/copper-after-restart.json"

cmp "${RUN_DIR}/ratsnest-before-restart.json" \
    "${RUN_DIR}/ratsnest-after-restart.json"

cmp "${RUN_DIR}/board-before-restart.svg" \
    "${RUN_DIR}/board-after-restart.svg"
```

---

## ⚠️ 18. Risks and Mitigations

| Risk | Mitigation |
|---|---|
| Checkout lacks Phase 3/4 implementation | Hard baseline gate |
| Frozen connectivity fixtures lack assets | Approved self-contained repair; never fixture-ID special-case |
| OpenAPI omits GET parameters | Separate approved OpenAPI repair |
| Response length scalar too narrow | Resolve before implementation; never clamp |
| Arc flattening changes tangency | Analytical narrow phase; flatten only adapter geometry |
| Scaled products overflow | Unscaled metric predicates with checked `i128` |
| Grid insertion explodes for long objects | Oversized-entry set and query-scan fallback |
| Broad phase misses boundary contact | Closed bounds and exact narrow phase |
| Union-find output depends on insertion order | Sorted contacts and post-sort component numbering |
| Union-find cannot delete incrementally | Full connectivity rebuild after conductive changes |
| 1:many pads accidentally auto-connect | Separate nodes and dedicated mutant |
| NPTH becomes a conductor | No NPTH union node |
| Region hole ignored | Region-material predicate and fixture |
| Zone intent leaks into connectivity/DRC | Separate metadata entry type; no `ConductiveNode` conversion |
| Candidate checker mutates state | Pure temporary snapshot; revision/history assertions |
| `strict_drc` blocks existing errors | Compare pre/post DRC error IDs only |
| Diagnostic location changes nondeterministically | Exact witness and lexicographic ties |
| Net-class pair rule uses wrong side | Required clearance is maximum of global and both classes |
| Region-width algorithm mishandles equality | Morphological screen plus exact fallback |
| Mask overlap misreported as sliver | Sliver only for positive material gaps |
| Silk text depends on fonts | Deterministic Phase 4 text envelope |
| Large full DRC holds SQLite write transaction | Complexity limits and incremental pair invalidation; correctness remains atomic |
| Input array order changes output | `BTreeMap`/`BTreeSet`, sorted pair keys, shuffle tests |
| Phase creeps into fill/export | No generated regions, no exporter code, explicit acceptance check |
