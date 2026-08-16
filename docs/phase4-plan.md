# Phase 4 Implementation Plan — Board Geometry, Placement, and Board SVG

> **Normative source:** `DESIGN.md`, especially §5.2 and §9 item 4. The frozen v1 contracts in `spec/v1/` remain authoritative for wire shapes. This plan follows the conventions established by `docs/phase1-plan.md`, `docs/phase2-plan.md`, and `docs/phase3-plan.md`.
>
> **Worker/reviewer:** DeepSeek V4 Pro implements each stage. Kimi K3 reviews the stated invariants, independently verifies pinned vectors, and rejects contract drift or phase creep.
>
> **Baseline warning:** the checkout inspected while this plan was prepared was a moving, partially implemented Phase 2 tree, not a completed Phase 3 baseline. Persistence/API work was uncommitted, and the Phase 3 projections and conformance additions described by `docs/phase3-plan.md` were not yet present. Start Phase 4 only from a committed, green Phase 3 baseline. Paths below are relative to that completed Phase 3 tree.

---

## 0. Mandatory contract-reconciliation gate

Kimi K3 must resolve the following issues before implementation. DeepSeek V4 Pro must not special-case fixture IDs, silently weaken validation, or change frozen contracts inside the Phase 4 implementation series.

### 0.1 Side-relative footprint graphics are not representable

`DESIGN.md` §5.2/§5.4 and `spec/v1/semantics.md` require `*.SilkS`, `*.Fab`, and `*.CrtYd` resolution. However, every `Graphic.layer` branch in the frozen `geometry.schema.json` references `PhysicalLayer`, so an asset containing `*.SilkS` is schema-invalid.

Required decision:

- **Recommended:** land a separately reviewed contract-repair prerequisite that introduces a footprint-graphic layer selector containing:
  - `*.SilkS`, `*.Fab`, `*.CrtYd`;
  - `F/B.SilkS`, `F/B.Fab`, `F/B.CrtYd`;
  - `User.Drawings`, `User.Comments`.
- Keep project copper absolute.
- If frozen v1 cannot be repaired, Phase 4 may support only absolute graphic layers and **cannot be declared compliant with the requested DESIGN behavior**.

### 0.2 Frozen build-item-4 fixtures contain contradictory expectations

At minimum:

- `outline.winding-normalization` describes rewinding a clockwise outer contour to CCW but expects the original clockwise path unchanged.
- `outline.curved-capsule` expects `32,000,000 um2`, which is the area of a coarse 90-degree-chord hexagon; the actual capsule area rounds to `36,566,371 um2`.
- `pads.smd.back-roundrect` should resolve its center to `(8000,19000)` under the frozen back transform, but its expected bounds are centered around `(8000,20000)`.
- Drill fixtures reuse the source `Drill` schema and cannot expose resolved world center, slot orientation, centerline, or bounds.
- `ResolvedPad` has one `shape` and one `bounds`, so it cannot prove per-layer overrides or separate copper/mask/paste/drill geometry.

Required resolution:

1. Correct erroneous expected values in a separately approved prerequisite, or formally mark the legacy output as a lossy summary.
2. Do **not** enlarge `conformance-fixture.schema.json` during Phase 4.
3. Add a private `fixtures/phase4` suite for complete resolved geometry.
4. Phase 4 implementation commits must show no changes to the approved contract baseline.

### 0.3 Gate exit criteria

Before Stage 1 begins, Kimi K3 records approval that:

- Phase 3 is complete and green;
- the graphic-layer selector decision is explicit;
- contradictory fixtures have an approved interpretation or correction;
- the approved `spec/v1`, `fixtures/v1`, and existing golden output baseline is immutable for the Phase 4 implementation series.

---

## 1. Scope

### 1.1 Included

- Typed board, footprint, geometry, layer, and rule wire types.
- `set_outline`, `set_stackup`, and `set_rules`.
- `place_part`, `move_part`, `rotate_part`, `flip_part`, and `unplace_part`.
- Exact footprint-to-board geometry resolution.
- SMD, PTH, and NPTH pads and all five frozen pad shapes.
- Round and slotted drills, offsets, plating, and slot rotation.
- Per-layer pad stacks and shape overrides.
- Mask/paste expansion and omitted paste.
- Zone-connect and thermal metadata preservation.
- Footprint graphics and courtyard projection.
- Closed line/arc board contours and cutouts.
- Placement bounds and deterministic placement checks.
- `GET /projects/:id/board`.
- `GET /projects/:id/render/board.svg`.
- Frozen `resolve_footprint` and `normalize_outline` conformance capabilities.
- Private Phase 4 conformance and mutation suites.

### 1.2 Deferred

- Trace/via/region rendering and copper connectivity.
- Spatial index and candidate queries.
- Copper DRC and ratsnest.
- Zone fill or automatic region generation.
- Board PNG.
- BOM/CPL/Gerber/Excellon.
- Browser editor.
- Automatic placement or routing.

---

## 2. Exact repository additions

Relative to the completed Phase 3 baseline:

```text
.
├── Cargo.toml                                      # modify: geometry dependency only
├── Cargo.lock                                      # modify
├── .cargo/
│   └── config.toml                                 # modify: phase4 aliases
├── .github/
│   └── workflows/
│       └── phase4.yml                              # new
│
├── crates/
│   ├── contracts/
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify
│   │   │   └── wire/
│   │   │       ├── mod.rs                         # modify
│   │   │       ├── common.rs                      # modify: SizeUm/BoundsUm helpers
│   │   │       ├── geometry.rs                    # new: exact geometry.schema DTOs
│   │   │       ├── layers.rs                      # new: exact layers.schema DTOs
│   │   │       ├── footprint.rs                   # new: exact footprint.schema DTOs
│   │   │       ├── board.rs                       # new: Board/Placement
│   │   │       ├── rules.rs                       # new: complete RuleSet DTOs
│   │   │       ├── assets.rs                      # modify: use typed Footprint
│   │   │       ├── operations.rs                  # modify: typed Phase 4 variants
│   │   │       ├── project.rs                     # modify: typed Board
│   │   │       └── read_models.rs                 # modify: typed BoardResponse
│   │   └── tests/
│   │       ├── geometry_wire_roundtrip.rs         # new
│   │       ├── footprint_wire_roundtrip.rs        # new
│   │       ├── board_wire_roundtrip.rs            # new
│   │       └── phase4_operation_wire.rs           # new
│   │
│   ├── core/
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify
│   │   │   ├── units.rs                           # modify: Size/Bounds/checked helpers
│   │   │   ├── angle.rs                           # modify: checked angle composition
│   │   │   ├── transform.rs                       # modify: checked two-stage transforms
│   │   │   ├── layer.rs                           # modify: typed selector resolution
│   │   │   ├── reducer.rs                         # modify
│   │   │   ├── operation_support.rs               # modify: enable Phase 4 operations
│   │   │   ├── reduce_error.rs                    # modify: board/placement failures
│   │   │   ├── geometry/
│   │   │   │   ├── mod.rs                        # new
│   │   │   │   ├── checked.rs                    # new: checked i64/i128 arithmetic
│   │   │   │   ├── bounds.rs                     # new: outward integer bounds
│   │   │   │   ├── fixed_trig.rs                 # new: deterministic CORDIC helpers
│   │   │   │   ├── arc.rs                        # new: arc validation/flattening
│   │   │   │   ├── path.rs                       # new: line/arc paths
│   │   │   │   ├── polygon.rs                    # new: ring normalization/predicates
│   │   │   │   ├── offset.rs                     # new: polygon mask/paste offset wrapper
│   │   │   │   └── shape.rs                      # new: pad shapes and analytical bounds
│   │   │   ├── footprint/
│   │   │   │   ├── mod.rs                        # new
│   │   │   │   ├── resolved.rs                   # new: resolved internal model
│   │   │   │   ├── pad.rs                        # new: pad/layer/aperture resolver
│   │   │   │   ├── drill.rs                      # new
│   │   │   │   ├── graphics.rs                   # new
│   │   │   │   └── resolver.rs                   # new: complete footprint resolver
│   │   │   ├── board/
│   │   │   │   ├── mod.rs                        # new
│   │   │   │   ├── outline.rs                    # new
│   │   │   │   ├── stackup.rs                    # new
│   │   │   │   ├── placement.rs                  # new
│   │   │   │   ├── invariants.rs                 # new
│   │   │   │   └── operations.rs                 # new
│   │   │   ├── assets/
│   │   │   │   └── validate.rs                   # modify: full geometry validation
│   │   │   └── checks/
│   │   │       ├── mod.rs                        # modify
│   │   │       ├── envelope.rs                   # modify
│   │   │       └── placement.rs                  # new
│   │   └── tests/
│   │       ├── shape_geometry.rs                  # new
│   │       ├── polygon_offsets.rs                 # new
│   │       ├── arc_geometry.rs                    # new
│   │       ├── outline_phase4.rs                  # new
│   │       ├── stackup_phase4.rs                  # new
│   │       ├── footprint_resolution_phase4.rs     # new
│   │       ├── placement_bounds.rs                # new
│   │       ├── board_reducer_phase4.rs            # new
│   │       ├── board_batch_atomicity.rs           # new
│   │       └── placement_checks_phase4.rs         # new
│   │
│   ├── persistence/
│   │   ├── src/
│   │   │   ├── repository.rs                      # modify: preload placed footprints
│   │   │   └── restore.rs                         # modify: Phase 4 replay validation
│   │   └── tests/
│   │       └── phase4_replay.rs                   # new
│   │
│   ├── projections/
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify
│   │   │   ├── xml.rs                             # new: shared deterministic XML writer
│   │   │   ├── wiring/
│   │   │   │   └── xml.rs                        # modify/re-export shared writer
│   │   │   └── board/
│   │   │       ├── mod.rs                        # new
│   │   │       ├── model.rs                      # new: sorted render model
│   │   │       ├── bounds.rs                     # new: viewBox bounds
│   │   │       ├── style.rs                      # new: fixed colors/styles
│   │   │       └── svg.rs                        # new
│   │   └── tests/
│   │       ├── board_svg.rs                       # new
│   │       └── board_determinism.rs               # new
│   │
│   ├── api/
│   │   ├── src/
│   │   │   ├── lib.rs                             # modify: routes
│   │   │   └── handlers/
│   │   │       ├── mod.rs                        # modify
│   │   │       ├── board.rs                      # new
│   │   │       └── render.rs                     # modify: board SVG
│   │   └── tests/
│   │       ├── api_board.rs                       # new
│   │       ├── api_board_svg.rs                   # new
│   │       └── data/phase4/
│   │           ├── footprint-board-demo-v1.json  # new; real digest
│   │           └── part-type-board-demo-v1.json  # new; real digest
│   │
│   └── conformance/
│       ├── src/
│       │   ├── target.rs                          # modify: enable frozen capabilities
│       │   ├── lib.rs                             # modify
│       │   ├── phase4/
│       │   │   ├── mod.rs                        # new
│       │   │   ├── case.rs                       # new
│       │   │   ├── discover.rs                   # new
│       │   │   ├── runner.rs                     # new
│       │   │   └── target.rs                     # new
│       │   └── bin/
│       │       └── okpcb-phase4-conformance.rs    # new
│       └── tests/
│           ├── phase4_conformance.rs              # new
│           ├── phase4_mutation_sentinels.rs       # new
│           └── support/
│               └── phase4_mutants.rs              # new
│
└── fixtures/
    ├── v1/                                         # unchanged after prerequisite repair
    └── phase4/
        ├── manifest.json
        ├── footprint/
        ├── transforms/
        ├── outline/
        ├── placement/
        └── svg/
            ├── front-back.case.json
            └── front-back.expected.svg
```

No new production crate and no SQLite migration are required.

### 2.1 Geometry dependency

Pin `clipper2-rust = "=1.1.0"` under `[workspace.dependencies]`, isolated behind `geometry/offset.rs`. Its API provides pure-Rust `Path64`/`Paths64` integer operations and polygon offsetting. Kimi K3 must separately approve its Boost-1.0 license and exact-version policy. Do not expose dependency types outside `geometry/offset.rs`.

If dependency approval is denied, implement the same integer-grid offset contract internally before proceeding; do not fall back to floating-point buffering.

---

## 3. Wire and core geometry types

### 3.1 Frozen wire DTOs

Mirror schema fields exactly:

- `PointUm { x_um: i64, y_um: i64 }`;
- `SizeUm { w_um: i64, h_um: i64 }`;
- `BoundsUm { min_x_um, min_y_um, max_x_um, max_y_um }`;
- `LineOrArcSegment`;
- `OutlineContour`;
- `BoardOutline`;
- `PadShape`;
- `Graphic`;
- `Drill`;
- `Pad`;
- `Footprint`;
- `Stackup`;
- `Placement`;
- `RuleSet`.

Use `#[serde(deny_unknown_fields)]`. JSON Schema validation remains authoritative before deserialization.

### 3.2 Internal resolved model

```rust
pub struct ResolvedFootprint {
    pub part_id: String,
    pub footprint_id: String,
    pub placement: Placement,
    pub pads: Vec<ResolvedPad>,
    pub graphics: Vec<ResolvedGraphic>,
    pub courtyard: Option<ResolvedCourtyard>,
    pub body_bounds: BoundsUm,
    pub courtyard_bounds: Option<BoundsUm>,
    pub render_bounds: BoundsUm,
}

pub struct ResolvedPad {
    pub object_ref: String,
    pub number: String,
    pub kind: PadKind,
    pub center: Point,
    pub orientation_mdeg: i64,
    pub copper: Vec<ResolvedAperture>,
    pub mask: Vec<ResolvedAperture>,
    pub paste: Vec<ResolvedAperture>,
    pub drill: Option<ResolvedDrill>,
    pub zone_connect: ZoneConnect,
    pub thermal: Option<ThermalOverride>,
    pub copper_bounds: Option<BoundsUm>,
    pub mask_bounds: Option<BoundsUm>,
    pub paste_bounds: Option<BoundsUm>,
    pub drill_bounds: Option<BoundsUm>,
    pub overall_bounds: BoundsUm,
}

pub struct ResolvedAperture {
    pub layer: PhysicalLayer,
    pub shape: ResolvedShape,
    pub bounds: BoundsUm,
}

pub enum ResolvedShape {
    Circle {
        center: Point,
        diameter_um: i64,
    },
    Rect {
        center: Point,
        size: Size,
        rotation_mdeg: i64,
    },
    RoundRect {
        center: Point,
        size: Size,
        radius_um: i64,
        rotation_mdeg: i64,
    },
    Oval {
        center: Point,
        size: Size,
        rotation_mdeg: i64,
    },
    Polygon {
        polygons: Vec<FixedPolygon>,
    },
}

pub enum ResolvedDrill {
    Round {
        center: Point,
        diameter_um: i64,
        plated: bool,
        bounds: BoundsUm,
    },
    Slot {
        center: Point,
        length_um: i64,
        width_um: i64,
        rotation_mdeg: i64,
        centerline_from: Point,
        centerline_to: Point,
        plated: bool,
        bounds: BoundsUm,
    },
}
```

Resolved types are derived, never persisted, and never included in asset digests.

---

## 4. Geometry semantics

### 4.1 Checked arithmetic

- Use `i128` for products, squared distances, shoelace sums, and Q32 numerators.
- Every subtraction, negation, rotation, and translation is checked.
- Final persisted/resolved points must remain within `[-1_000_000_000, 1_000_000_000]`.
- Bounds use mathematical outward rounding:
  - lower exact value → floor;
  - upper exact value → ceil.
- Odd pad dimensions legitimately produce half-micrometre boundaries before outward integer bounding.

### 4.2 Shape math

| Shape | Exact internal interpretation |
|---|---|
| Circle | Radius `diameter / 2`; odd diameter supported |
| Rect | Oriented rectangle centered on pad |
| Roundrect | Rectangle with `0 < radius <= min(w,h)/2` |
| Oval | Capsule; major axis is the larger size axis |
| Polygon | Outer ring plus zero or more holes |

Analytical support-function bounds:

```text
rect:
  ex = |cos| * w/2 + |sin| * h/2
  ey = |sin| * w/2 + |cos| * h/2

roundrect:
  ix = w/2 - r
  iy = h/2 - r
  ex = |cos| * ix + |sin| * iy + r
  ey = |sin| * ix + |cos| * iy + r

horizontal oval:
  axis = (w - h)/2
  r = h/2
  ex = |cos| * axis + r
  ey = |sin| * axis + r
```

Use Q32 numerators and outward division; do not convert to `f64`.

Pinned examples:

- `1200 × 800`, radius `200`, resolved angle `240000`, center `(8000,19000)`:
  - bounds `(7426,18353)–(8574,19647)`.
- Odd `1001 × 501` rectangle at `45000`:
  - bounds `(-532,-532)–(532,532)`.

### 4.3 Mask/paste expansion

Apply expansion **after** layer resolution and shape override selection.

| Shape | Expansion `e` |
|---|---|
| Circle | `diameter' = diameter + 2e` |
| Rect | `w' = w + 2e`, `h' = h + 2e` |
| Roundrect | `w'/h' = size + 2e`, `r' = max(0, r + e)` |
| Oval | Both dimensions increase by `2e` |
| Polygon | Integer-grid Minkowski offset with round joins |

Reject an aperture if no positive-area geometry remains.

For polygon offsets:

- Private scale: `POLY_SCALE = 1024` units per micrometre.
- Input coordinate maximum remains safely within `i64` after scaling.
- Use `FillRule::NonZero`, `JoinType::Round`, `EndType::Polygon`.
- Arc tolerance: `256` scaled units, exactly `0.25 um`.
- Canonicalize output:
  - outer rings CCW;
  - holes CW;
  - rotate each ring to its lexicographically smallest vertex;
  - sort components by bounds, area, then vertex sequence.
- Private conformance JSON represents coordinates as integer scaled units; never emit JSON floats.

### 4.4 Arc policy

Original line/arc paths remain authoritative and are persisted unchanged except winding normalization.

Derived flattening policy:

```text
grid                    = 1024 units / um
maximum sagitta         = 256 grid units = 0.25 um
maximum angular step    = 5000 mdeg
maximum segments/arc    = 65536
maximum derived vertices/request = 1,000,000
```

Implementation:

1. Validate start and end differ.
2. Validate equal squared integer radius from center.
3. Determine directed sweep with deterministic fixed-point CORDIC; do not use platform `atan2`.
4. Choose the smallest segment count satisfying both maximum-step and maximum-sagitta constraints.
5. Generate intermediate points on the scaled grid.
6. Preserve exact submitted start/end points.
7. Remove consecutive duplicate derived vertices.
8. Return `GEOMETRY_COMPLEXITY_LIMIT` rather than allocating beyond limits.

Use the same flattening function for:

- outline topology predicates;
- polygon conversion for placement checks;
- SVG line/arc path emission;
- conformance-normalized geometry.

Analytical arc extrema, rather than flattened vertices, determine bounds. Outline area uses fixed-point circular-segment integration and rounds half-away-from-zero to integer `um2`.

---

## 5. Footprint geometry resolution

### 5.1 Resolution order

For every placed part:

1. Resolve exact part type from `{id, version, digest}`.
2. Resolve the selected package variant.
3. Resolve its exact footprint.
4. Validate the stackup.
5. Resolve pads, drills, graphics, and courtyard.
6. Compute per-primitive and aggregate bounds.
7. Sort derived pads by pad number and graphics by graphic ID.
8. Leave immutable asset array order and bytes untouched.

### 5.2 Pad transform

Pad center:

```text
world_center =
  placement_transform(
    footprint_point = pad.at,
    footprint.origin
  )
```

Pad-local polygon vertex:

```text
stage 1:
  footprint_point =
    pad.at + rotate(pad.rotation_mdeg, vertex)

stage 2:
  world_point =
    placement.position
    + rotate(
        placement.rotation_mdeg,
        side_mirror(footprint_point - footprint.origin)
      )
```

Each stage rounds independently using Q32. Never compose the transforms and round once.

Pad orientation:

```text
front = normalize(placement.rotation + pad.rotation)
back  = normalize(placement.rotation + 180000 - pad.rotation)
```

### 5.3 Pad kinds

#### 5.3.1 SMD

- `copper.mode == "surface"` required.
- `drill == null`.
- Resolve the surface selector to one physical copper layer.
- Paste is optional; an empty array means no aperture.
- Conductive on its resolved copper layer only.

#### 5.3.2 PTH

- `copper.mode == "span"` required.
- Drill required and plated.
- Expand `F.Cu → B.Cu` through the actual stackup in front-to-back order.
- Back placement does not reverse or rename the span.
- Paste layers must be empty.
- Explicit F/B mask layers remain on their physical sides.

#### 5.3.3 NPTH

- `copper == null`.
- Drill required and non-plated.
- No conductive layers.
- Paste layers empty.
- May have mask apertures.
- Never participates in electrical connectivity.

### 5.4 Per-layer pad stacks and shape overrides

For each aperture layer:

1. Resolve its selector.
2. Resolve every override selector against the same placement side.
3. Reject two override entries that collapse onto the same physical layer.
4. Select the matching override shape or the base pad shape.
5. Apply mask/paste expansion.
6. Compute bounds.

Inner PTH layers use the base shape because the frozen override selector does not admit `In1.Cu` or `In2.Cu`.

### 5.5 Drills

Round drill center:

```text
center_fp =
  pad.at + rotate(pad.rotation, drill.offset)
```

Slot orientation:

```text
local_slot_angle = pad.rotation + drill.rotation

front =
  normalize(placement.rotation + local_slot_angle)

back =
  normalize(placement.rotation + 180000 - local_slot_angle)
```

Slot semantics:

```text
radius = width / 2
half_centerline = (length - width) / 2
```

At zero rotation, the centerline lies on local +X/−X.

Pinned vectors:

- `1200 × 600`, angle `0`: centerline `(-300,0)–(300,0)`, bounds `(-600,-300)–(600,300)`.
- Same slot at `90000`: centerline `(0,-300)–(0,300)`, bounds `(-300,-600)–(300,600)`.
- Placement `B/90000`, pad angle `30000`, drill angle `15000`: resolved slot angle `225000`.

### 5.6 Mask/paste and copper separation

- Copper geometry is never changed by mask/paste expansion.
- Mask and paste aperture lists are resolved independently.
- Empty paste lists remain empty and render nothing.
- Negative expansion may shrink or eliminate an aperture; an eliminated aperture is a semantic error rather than an empty polygon.
- Expansion occurs in the aperture's local shape frame before the placement transform, except polygon offsetting, whose fixed-grid output is transformed after canonical offset generation.

### 5.7 Zone-connect and thermal overrides

- Preserve `zone_connect` and `thermal` in `ResolvedPad`.
- Require `thermal != null` exactly when `zone_connect == "thermal"`.
- Board SVG adds `data-zone-connect`, spoke count, width, gap, and angle attributes.
- Do not draw thermal spokes; no zone/region interaction exists until Phase 6.

### 5.8 Graphics and courtyard

Support all frozen graphic types:

- line;
- arc;
- polygon;
- rect;
- circle;
- text.

Rules:

- Back placement reverses arc direction.
- Back placement reverses ring winding, followed by canonical rewinding.
- Text mirror state is `graphic.mirrored XOR placement.side == B`.
- Absolute layers remain unchanged.
- Side-relative layers resolve only after the Stage 0 contract repair.
- User layers never rename.
- Courtyard has no stored layer; assign `F.CrtYd` or `B.CrtYd` from placement side.
- Transform courtyard rings with the same two-stage placement pipeline as all other footprint geometry.

---

## 6. Placement and layer transform contract

### 6.1 Exact point transform

```text
local = footprint_point - footprint.origin

front:
  world = placement.position
        + rotate(placement.rotation, local.x, local.y)

back:
  world = placement.position
        + rotate(placement.rotation, -local.x, local.y)
```

Verified cardinal vectors for position `(10000,20000)` and local `(1000,2000)`:

| Rotation | Front | Back |
|---:|---|---|
| `0` | `(11000,22000)` | `(9000,22000)` |
| `90000` | `(8000,21000)` | `(8000,19000)` |
| `180000` | `(9000,18000)` | `(11000,18000)` |
| `270000` | `(12000,19000)` | `(12000,21000)` |

### 6.2 Rotation normalization

- Normalize every external millidegree input into `[0, 360000)` before storage.
- Use checked addition/subtraction before normalization.
- Preserve normalized placement rotation when flipping; do not add an implicit half-turn.
- Apply Q32 rounding half-away-from-zero at each frozen transform stage.

### 6.3 Side-relative layer resolution

| Selector | Front | Back |
|---|---|---|
| `*.Cu` | `F.Cu` | `B.Cu` |
| `*.Mask` | `F.Mask` | `B.Mask` |
| `*.Paste` | `F.Paste` | `B.Paste` |
| `*.SilkS` | `F.SilkS` | `B.SilkS` |
| `*.Fab` | `F.Fab` | `B.Fab` |
| `*.CrtYd` | `F.CrtYd` | `B.CrtYd` |

Absolute `F.*`, `B.*`, `In1.Cu`, `In2.Cu`, `Edge.Cuts`, and user layers never rename.

### 6.4 Flipped holes and pad stacks

- A hole center follows the same X-mirror-then-rotate placement transform as its owning pad geometry.
- A slot's direction changes according to the back-orientation formula in §5.5.
- PTH copper spans remain physical stackup spans and are not reversed when the footprint is flipped.
- Explicit physical mask/paste layers remain explicit; only side-relative selectors swap surfaces.
- Inner layers retain their names and order.

---

## 7. Exact Phase 4 board-domain operations

All operations remain inside the frozen operation envelope. The operation JSON below is the exact per-item payload under `operations[]`.

### 7.1 `set_outline`

```json
{
  "type": "set_outline",
  "outline": {
    "contours": [
      {
        "id": "outline_outer",
        "kind": "outer",
        "start": { "x_um": 0, "y_um": 0 },
        "segments": [
          {
            "kind": "line",
            "to": { "x_um": 40000, "y_um": 0 }
          },
          {
            "kind": "arc",
            "to": { "x_um": 40000, "y_um": 30000 },
            "center": { "x_um": 40000, "y_um": 15000 },
            "direction": "ccw"
          },
          {
            "kind": "line",
            "to": { "x_um": 0, "y_um": 30000 }
          },
          {
            "kind": "line",
            "to": { "x_um": 0, "y_um": 0 }
          }
        ]
      }
    ]
  }
}
```

Preconditions:

- Empty outline is allowed only when placements and copper are empty.
- A non-empty outline has exactly one outer contour.
- Contour IDs are unique.
- Every path closes exactly: final `to == start`.
- No zero-length line.
- Every arc has distinct endpoints and equal squared radii.
- No self-cross or self-touch except adjacent shared endpoints.
- Cutouts lie strictly inside the outer contour.
- Cutouts do not touch, overlap, or nest.
- Coordinate and complexity limits hold.

Normalization:

- Outer contour is CCW.
- Cutouts are CW.
- Reversal preserves the original start point, reverses segment order, and swaps arc direction.
- Output order is outer first, then cutouts lexicographically by ID.

Effect: replace `board.outline`.

Result IDs:

```json
["board:outline"]
```

Changing a valid outline may create placement diagnostics; it is not structurally rejected merely because an existing placement becomes outside.

### 7.2 `set_stackup`

```json
{
  "type": "set_stackup",
  "stackup": {
    "board_thickness_um": 1600,
    "layers": [
      { "name": "F.Cu", "kind": "copper", "thickness_um": 35 },
      { "name": "In1.Cu", "kind": "copper", "thickness_um": 35 },
      { "name": "In2.Cu", "kind": "copper", "thickness_um": 35 },
      { "name": "B.Cu", "kind": "copper", "thickness_um": 35 }
    ]
  }
}
```

Preconditions:

- An empty layer list is allowed only when placements and copper are empty.
- Complete sequences are exactly:
  - `F.Cu, B.Cu`;
  - `F.Cu, In1.Cu, B.Cu`;
  - `F.Cu, In1.Cu, In2.Cu, B.Cu`.
- No duplicate or gapped layers.
- Board thickness is at least total copper thickness.
- Existing project copper and net-class preferences may not reference a removed layer.
- Every placed footprint re-resolves successfully under the candidate stackup.

Effect: replace `board.stackup`, preserving submitted physical order.

Result IDs:

```json
["board:stackup"]
```

### 7.3 `set_rules`

```json
{
  "type": "set_rules",
  "rules": {
    "copper": {
      "min_track_width_um": 200,
      "min_clearance_um": 200,
      "min_edge_clearance_um": 250,
      "min_region_width_um": 200
    },
    "vias": {
      "min_diameter_um": 600,
      "min_drill_um": 300,
      "min_annular_ring_um": 150
    },
    "drills": {
      "min_pth_drill_um": 300,
      "min_npth_drill_um": 500,
      "min_slot_width_um": 500,
      "min_hole_to_hole_um": 250,
      "min_copper_to_hole_um": 200,
      "min_hole_to_edge_um": 300
    },
    "mask": {
      "min_sliver_um": 100,
      "min_expansion_um": 0
    },
    "silk": {
      "min_width_um": 100,
      "min_clearance_to_mask_um": 100
    },
    "placement": {
      "courtyard_clearance_um": 200,
      "component_to_edge_um": 250
    }
  }
}
```

Preconditions/effect:

- Complete replacement; there are no merge semantics.
- The frozen operation has no `clear_rules`.
- Existing violations become diagnostics.
- Copper/via/drill/mask/silk DRC enforcement remains Phase 5; Phase 4 consumes only placement rules.

Result IDs:

```json
["board:rules"]
```

### 7.4 `place_part`

```json
{
  "type": "place_part",
  "part_id": "part_u1",
  "position": { "x_um": 20000, "y_um": 15000 },
  "rotation_mdeg": -90000,
  "side": "F"
}
```

Preconditions:

- Circuit part exists.
- No placement already exists.
- Outline is non-empty and valid.
- Stackup is complete.
- Rules are non-null.
- Exact part type, package variant, and footprint resolve.
- Full footprint resolution stays within the coordinate domain.

Effect:

- Normalize `-90000 → 270000`.
- Insert placement sorted by `part_id`.
- Outside-board/courtyard problems commit as placement diagnostics.

Result:

```json
["part_u1"]
```

### 7.5 `move_part`

```json
{
  "type": "move_part",
  "part_id": "part_u1",
  "position": { "x_um": 22000, "y_um": 16000 }
}
```

- Placement must exist.
- Replace only `position`.
- Preserve rotation and side.
- Candidate geometry must resolve without overflow.

### 7.6 `rotate_part`

```json
{
  "type": "rotate_part",
  "part_id": "part_u1",
  "rotation_mdeg": 450000
}
```

- Placement must exist.
- Rotation is an **absolute replacement**, not a delta.
- Normalize `450000 → 90000`.
- Preserve position and side.

### 7.7 `flip_part`

```json
{
  "type": "flip_part",
  "part_id": "part_u1",
  "side": "B"
}
```

- Placement must exist.
- Side is an explicit target, not “toggle”.
- Preserve canonical position and rotation exactly.
- Setting the current side is state-equivalent success; a new envelope still advances revision.
- Re-resolve layers, pad geometry, graphics, courtyard, and drill orientation.
- Never add an implicit `180000` to stored placement rotation.

### 7.8 `unplace_part`

```json
{
  "type": "unplace_part",
  "part_id": "part_u1"
}
```

- Placement must exist.
- Remove only the placement.
- Preserve circuit part, fab row, nets, and copper.
- Future copper may become disconnected but is not cascaded.

### 7.9 Reducer integration

Enable exactly these eight previously deferred operations.

Extend `ChangeSet` with sorted sets/flags:

```text
outline_changed
stackup_changed
rules_changed
placed_parts
moved_parts
rotated_parts
flipped_parts
unplaced_parts
geometry_affected_parts
```

All preconditions are evaluated against the candidate produced by earlier operations in the same batch. A failure rolls back the entire batch and emits no diagnostics delta or persistence side effect.

---

## 8. Outline, placement bounds, and checks

### 8.1 Outline representation

- Snapshot stores original line/arc primitives.
- Do not automatically simplify or merge segments.
- Segment order is geometric and preserved unless winding reversal is required.
- Bounds include directed arc cardinal extrema.
- Combined board material is the outer contour minus all cutouts.

### 8.2 Placement bounds

For each placement derive:

- `body_bounds`: pads, mask/paste, drills, and graphics;
- `courtyard_bounds`: transformed courtyard, if present;
- `render_bounds`: union of body and courtyard;
- per-layer bounds for renderer and future spatial index.

Bounds are derived, not persisted.

### 8.3 Placement diagnostics

A full O(n²) recomputation is acceptable in Phase 4; Phase 5 may index it without changing output.

Stable codes:

| Code | Severity | Meaning |
|---|---|---|
| `PLACEMENT_PART_UNPLACED` | error | Circuit part has no placement |
| `PLACEMENT_OUTSIDE_OUTLINE` | error | Component envelope leaves outer contour |
| `PLACEMENT_INTERSECTS_CUTOUT` | error | Component/drill intersects a cutout |
| `PLACEMENT_EDGE_CLEARANCE` | error | Gap to edge is below `component_to_edge_um` |
| `PLACEMENT_COURTYARD_OVERLAP` | error | Two courtyard/material regions touch or overlap |
| `PLACEMENT_COURTYARD_CLEARANCE` | error | Courtyard gap is below configured clearance |
| `PLACEMENT_COURTYARD_MISSING` | warning | Footprint has no courtyard; conservative body AABB used |

Rules:

- Diagnostics belong to `checks.placement`, not `checks.drc`.
- `strict_drc` therefore does not reject placement-only errors.
- IDs use the Phase 3 diagnostic-ID hash rules.
- Pair diagnostics sort object refs before hashing.
- Locations use the lexicographically smallest intersection point or deterministic nearest-pair midpoint.
- Diagnostic arrays sort by ID.

---

## 9. Deterministic board SVG projection

### 9.1 Pure interface

```rust
pub fn render_board_svg(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> Result<Vec<u8>, BoardRenderError>;
```

No I/O, clock, randomness, caching state, font discovery, or snapshot mutation.

### 9.2 Rendered content

Phase 4 renders:

- board substrate;
- outer contour and cutouts;
- stackup-aware copper pad layers;
- mask and paste apertures;
- PTH/NPTH round holes and slots;
- footprint silk/fab/user graphics;
- courtyard rings;
- text graphics.

It deliberately does not render traces, vias, regions, or zones until their owning phase.

### 9.3 Coordinate mapping and viewBox

SVG Y is down, so emit every board point as:

```text
svg_x = world_x
svg_y = -world_y
```

Do not use one global negative-scale transform; explicit Y conversion prevents upside-down text.

Bounds source:

1. Exact outline bounds.
2. All resolved placement render bounds.
3. Graphic stroke extents.
4. Text's declared deterministic box.

Fallback for an empty board:

```text
world bounds = (0,0)–(10000,10000)
```

Fixed margin:

```text
MARGIN_UM = 1000
```

ViewBox:

```text
x      = min_x - 1000
y      = -(max_y + 1000)
width  = max_x - min_x + 2000
height = max_y - min_y + 2000
```

All viewBox values are decimal integers.

### 9.4 Layer/group order

Exact paint order:

1. `layer-background`;
2. `board-substrate`;
3. copper groups in reverse physical stackup order:
   - `B.Cu`;
   - `In2.Cu`, when present;
   - `In1.Cu`, when present;
   - `F.Cu`;
4. `B.Mask`;
5. `B.Paste`;
6. `B.Fab`;
7. `B.SilkS`;
8. `F.Mask`;
9. `F.Paste`;
10. `F.Fab`;
11. `F.SilkS`;
12. `User.Drawings`;
13. `User.Comments`;
14. `B.CrtYd`;
15. `F.CrtYd`;
16. `layer-drills`;
17. `layer-outline`.

Emit every fixed surface/user/courtyard group even when empty. Emit only copper groups present in the actual stackup.

Within a layer:

- placements sort by `part_id`;
- pads sort by pad number;
- graphics sort by graphic ID;
- output never depends on snapshot array order.

### 9.5 IDs

Reuse Phase 3's base64url-without-padding `dom_token`.

```text
layer--{layer-token}
placement--{part-token}--{layer-token}
pad--{part-token}--{pad-token}--copper--{layer-token}
pad--{part-token}--{pad-token}--mask--{layer-token}
pad--{part-token}--{pad-token}--paste--{layer-token}
graphic--{part-token}--{graphic-token}--{layer-token}
courtyard--{part-token}--{layer-token}
drill--{part-token}--{pad-token}
outline--{contour-token}
```

Raw IDs/numbers remain in escaped `data-*` attributes.

### 9.6 Stroke/fill conventions

| Geometry | Convention |
|---|---|
| Substrate | `fill:#174f36; opacity:0.45; fill-rule:evenodd` |
| F.Cu pads | `fill:#d6a84b; opacity:0.92` |
| In1.Cu | `fill:#ef6c57; opacity:0.58` |
| In2.Cu | `fill:#8b5cf6; opacity:0.58` |
| B.Cu | `fill:#4b91d1; opacity:0.72` |
| Mask aperture | Green translucent fill plus `40 um` outline |
| Paste aperture | `fill:#cbd5e1; opacity:0.70` |
| F.SilkS | `color:#f8fafc` |
| B.SilkS | `color:#93c5fd` |
| Fab | Cyan, dashed |
| Courtyard | Magenta, `50 um`, dashed |
| User | Yellow |
| Drill | Dark fill, `25 um` light outline |
| Board outline | White, `100 um`, no fill |

Graphic width comes from the footprint. Filled primitives use `fill:currentColor; stroke:none`; unfilled primitives use `fill:none; stroke:currentColor`.

### 9.7 Shape emission

- Circle → `<circle>`.
- Rect/roundrect/oval → `<rect>` with deterministic center rotation.
- Polygon/multi-polygon → `<path fill-rule="evenodd">`.
- Line/arc → `<path>`, with arcs flattened by the frozen Phase 4 policy.
- Slot → capsule path from resolved centerline and radius.
- Text:
  - fixed `monospace` family;
  - `font-size = font_size.h_um`;
  - `textLength = Unicode scalar count × font_size.w_um`;
  - `lengthAdjust="spacingAndGlyphs"`;
  - deterministic anchor/baseline mapping;
  - resolved mirror applied around text origin.

### 9.8 Exact document contract

```xml
<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg"
     viewBox="X Y W H"
     width="W"
     height="H"
     role="img"
     aria-labelledby="board-title board-desc"
     data-project-id="..."
     data-revision="..."
     data-linear-unit="um">
  <title id="board-title">...</title>
  <desc id="board-desc">...</desc>
  <style>...</style>
  <g id="layer-background">...</g>
  <g id="board-substrate">...</g>
  ...
  <g id="layer-drills">...</g>
  <g id="layer-outline">...</g>
</svg>
```

Requirements:

- UTF-8;
- LF only;
- exactly one trailing newline;
- fixed attribute order;
- complete XML escaping;
- no timestamps, comments, random IDs, external assets, or host paths;
- response header exactly `Content-Type: image/svg+xml`;
- golden SVG and SHA-256 pinned by tests.

---

## 10. API and persistence

### 10.1 New active routes

| Method | Route | Result |
|---|---|---|
| `GET` | `/api/v1/projects/:id/board` | Frozen `BoardResponse` |
| `GET` | `/api/v1/projects/:id/render/board.svg` | Raw `image/svg+xml` |

`BoardResponse`:

```json
{
  "project_id": "proj_example",
  "revision": 4,
  "board": {
    "outline": { "contours": [] },
    "stackup": {
      "board_thickness_um": 1600,
      "layers": []
    },
    "placements": [],
    "copper": {
      "traces": [],
      "vias": [],
      "zone_intents": [],
      "regions": []
    },
    "rules": null
  }
}
```

### 10.2 Persistence behavior

- No schema migration.
- Operation envelopes remain generic canonical JSON rows.
- Before reduce/replay/render, persistence loads exact assets for all involved parts.
- Missing or digest-mismatched stored assets are internal corruption, not client `422`.
- `migrate_part_asset` on a placed part must re-resolve the new footprint under the current placement/stackup.
- Restart/genesis replay must reproduce snapshot, checks, bounds, and SVG bytes exactly.
- Rendering occurs inside the existing blocking repository task, not on Tokio worker threads.

---

## 11. Conformance harness extension

### 11.1 Frozen v1 harness

Enable these existing production capabilities in `CoreTarget`:

- `resolve_footprint`;
- `normalize_outline`.

Require all previously enabled capabilities too:

- `normalize_angle`;
- `transform_geometry`;
- `resolve_layers`;
- `resolve_binding`.

Run every existing build-item-4 pad, drill, and outline fixture after Stage 0 reconciliation.

### 11.2 Private Phase 4 suite

Private enum:

```rust
enum Phase4Capability {
    FootprintGeometry,
    OutlineGeometry,
    BoardOperations,
    PlacementChecks,
    BoardSvg,
}
```

Required fixture catalog:

```text
fixtures/phase4/
├── manifest.json
├── footprint/
│   ├── smd-all-shapes.case.json
│   ├── pth-all-shapes-four-layer.case.json
│   ├── npth-all-shapes.case.json
│   ├── per-layer-front.case.json
│   ├── per-layer-back.case.json
│   ├── mask-paste-expansion.case.json
│   ├── no-paste.case.json
│   ├── round-drill-offset.case.json
│   ├── slot-front.case.json
│   ├── slot-back.case.json
│   ├── zone-thermal.case.json
│   ├── graphics-all-front.case.json
│   ├── graphics-all-back.case.json
│   └── courtyard-rings-back.case.json
├── transforms/
│   ├── front-verified-vectors.case.json
│   ├── back-verified-vectors.case.json
│   ├── nested-two-stage-rounding.case.json
│   ├── side-relative-all.case.json
│   └── inner-and-absolute-unchanged.case.json
├── outline/
│   ├── rectangle-cutout.case.json
│   ├── mixed-line-arc.case.json
│   ├── winding-reversal.case.json
│   ├── reject-open.case.json
│   ├── reject-self-intersection.case.json
│   └── reject-cutout-touch.case.json
├── placement/
│   ├── rotated-odd-bounds.case.json
│   ├── outside-outline.case.json
│   ├── cutout-intersection.case.json
│   ├── courtyard-overlap.case.json
│   └── batch-atomicity.case.json
└── svg/
    ├── front-back.case.json
    └── front-back.expected.svg
```

Every footprint case checks complete per-layer aperture geometry, not only one nominal shape.

### 11.3 Mutation sentinels

| Mutant | Killed by |
|---|---|
| Mirror local Y instead of X | `back-verified-vectors` |
| Rotate before mirror | `nested-two-stage-rounding` |
| Compose both stages and round once | `nested-two-stage-rounding` |
| Do not normalize reducer angle | Board operation case |
| Flip absolute F/B layers | `inner-and-absolute-unchanged` |
| Rename inner layers | `inner-and-absolute-unchanged` |
| Reverse PTH span on back | `per-layer-back` |
| Apply override before side resolution | `per-layer-back` |
| Ignore layer override | `per-layer-front` |
| Treat NPTH as conductive | `npth-all-shapes` |
| Mark NPTH plated | `npth-all-shapes` |
| Ignore pad angle in slot orientation | `slot-back` |
| Ignore mask/paste expansion | `mask-paste-expansion` |
| Apply expansion to copper | `mask-paste-expansion` |
| Invent paste for empty array | `no-paste` |
| Drop thermal metadata | `zone-thermal` |
| Fail to reverse back arc direction | `graphics-all-back` |
| Fail to toggle text mirror | `graphics-all-back` |
| Fill a board cutout | `rectangle-cutout`/SVG |
| Rectangle-only rotated bounds | `rotated-odd-bounds` |
| Depend on snapshot array order | SVG determinism |
| Fail XML escaping | SVG golden |

Each sentinel asserts the exact fixture ID and first differing JSON Pointer or SVG byte offset.

---

## 12. Worker/reviewer execution order

### Stage 0 — Baseline and contract audit

**DeepSeek V4 Pro**

- Rebase onto completed Phase 3.
- Run Phase 1–3 chains unchanged.
- Record exact contract/fixture contradictions from §0.
- Do not write Phase 4 code until decisions are committed.

**Kimi K3**

- Confirm completed persistence/API/projections/conformance crates.
- Approve or reject the footprint-graphic contract repair.
- Approve corrected build-item-4 fixture semantics.
- Confirm no Phase 4 implementation commit edits contracts or golden boards.

### Stage 1 — Typed wire model and geometry foundation

**DeepSeek V4 Pro**

- Replace board/footprint `Value` placeholders with exact DTOs.
- Add checked arithmetic, fixed trig, bounds, rings, arcs, and polygon offsets.
- Extend asset validation.

**Kimi K3**

- Compare every field/nullability with the four frozen schemas.
- Verify no JSON floats or unknown-field tolerance.
- Independently verify odd-size and rotated bounds.
- Audit the pinned polygon dependency.

### Stage 2 — Outline and stackup

**DeepSeek V4 Pro**

- Implement path validation, winding normalization, bounds, area, and cutout predicates.
- Implement stackup validation and candidate compatibility.

**Kimi K3**

- Verify path reversal preserves start and reverses arcs.
- Test tangency, self-touch, and cutout-touch.
- Verify empty versus complete board states.

### Stage 3 — Footprint and placement resolution

**DeepSeek V4 Pro**

- Resolve every pad kind, shape, and layer.
- Implement drills, expansions, overrides, graphics, and courtyard.
- Add complete bounds tests.

**Kimi K3**

- Recalculate front/back vectors independently.
- Verify two-stage rounding.
- Verify physical PTH spans and absolute layers.
- Verify no NPTH conductivity.

### Stage 4 — Reducer and placement checks

**DeepSeek V4 Pro**

- Enable eight board operations.
- Extend `ChangeSet`.
- Add placement checks and diagnostic deltas.
- Add replay tests.

**Kimi K3**

- Review preconditions and batch order.
- Verify no cascades.
- Verify outside/courtyard errors commit.
- Verify `strict_drc` ignores placement-only errors.

### Stage 5 — Board projection and API

**DeepSeek V4 Pro**

- Add sorted board render model.
- Implement exact SVG writer.
- Add board/read/render handlers.

**Kimi K3**

- Parse SVG independently.
- Verify viewBox and Y inversion.
- Check every layer/group/ID.
- Repeat rendering and compare hashes.

### Stage 6 — Conformance and CI

**DeepSeek V4 Pro**

- Enable frozen capabilities.
- Add private Phase 4 suite and mutants.
- Add `phase4.yml`.
- Run Cargo and curl chains.

**Kimi K3**

- Kill every named mutant.
- Verify restart/genesis replay.
- Reject ignored tests or output-blessing commands.
- Confirm no Phase 5+ route or behavior appeared.

---

## 13. Acceptance criteria

Phase 4 is complete only when:

1. Phase 1–3 remain green.
2. Stage 0 contract contradictions have an explicit approved resolution.
3. Board/footprint/geometry/rule DTOs exactly mirror contracts.
4. No project geometry uses floating-point persistence.
5. Every SMD/PTH/NPTH × shape combination resolves.
6. Round and slotted PTH/NPTH drills resolve with correct plating.
7. Back slot orientation includes placement, pad, drill, and mirror terms.
8. Mask/paste expansion and omission are exact.
9. Per-layer overrides apply after side resolution.
10. Zone/thermal metadata survives resolution.
11. Every graphic kind and courtyard renders on the correct layer.
12. Front/back point vectors match frozen Q32 results.
13. Absolute and inner layers never rename.
14. PTH spans remain physical and stackup-aware.
15. Outline closure, winding, self-intersection, and cutouts are validated.
16. Arc flattening is deterministic and complexity-bounded.
17. All eight board operations are enabled and atomic.
18. Later copper/fab operations remain deferred.
19. Placement rotation inputs normalize before persistence.
20. Flip preserves stored position and rotation.
21. Board arrays have canonical deterministic ordering.
22. Placement diagnostics are stable and schema-valid.
23. `GET /board` validates against `BoardResponse`.
24. Board SVG is exact-byte deterministic.
25. SVG layer and element IDs are unique and stable.
26. Empty and populated boards render without hidden state.
27. Restart and genesis replay reproduce snapshot/checks/SVG.
28. Frozen/private conformance suites pass.
29. Every Phase 4 mutant is killed.
30. No PNG, routing, spatial index, exporter, browser, KiCad, or automatic placement code is introduced.

---

## 14. Exact Cargo acceptance chain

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

cargo test --locked -p okpcb-contracts --test geometry_wire_roundtrip
cargo test --locked -p okpcb-contracts --test footprint_wire_roundtrip
cargo test --locked -p okpcb-contracts --test board_wire_roundtrip
cargo test --locked -p okpcb-contracts --test phase4_operation_wire

cargo test --locked -p okpcb-core --test shape_geometry
cargo test --locked -p okpcb-core --test polygon_offsets
cargo test --locked -p okpcb-core --test arc_geometry
cargo test --locked -p okpcb-core --test outline_phase4
cargo test --locked -p okpcb-core --test stackup_phase4
cargo test --locked -p okpcb-core --test footprint_resolution_phase4
cargo test --locked -p okpcb-core --test placement_bounds
cargo test --locked -p okpcb-core --test board_reducer_phase4
cargo test --locked -p okpcb-core --test board_batch_atomicity
cargo test --locked -p okpcb-core --test placement_checks_phase4

cargo test --locked -p okpcb-persistence --test phase4_replay

cargo test --locked -p okpcb-projections --test board_svg
cargo test --locked -p okpcb-projections --test board_determinism

cargo test --locked -p okpcb-api --test api_board
cargo test --locked -p okpcb-api --test api_board_svg

cargo test --locked -p okpcb-conformance --test phase4_conformance
cargo test --locked -p okpcb-conformance --test phase4_mutation_sentinels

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
  --require-capability normalize_outline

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
  -- validate \
  --fixtures fixtures/phase4

cargo run \
  --locked \
  -p okpcb-conformance \
  --bin okpcb-phase4-conformance \
  -- self-test \
  --fixtures fixtures/phase4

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

# Repeat determinism-sensitive suites.
cargo test --locked -p okpcb-core --test footprint_resolution_phase4
cargo test --locked -p okpcb-persistence --test phase4_replay
cargo test --locked -p okpcb-projections --test board_determinism
cargo test --locked -p okpcb-conformance --test phase4_mutation_sentinels

# Phase 4 implementation itself must not alter approved contracts/goldens.
git diff --exit-code -- spec/v1 fixtures/v1 golden
```

---

## 15. Exact curl smoke chain

```sh
set -euo pipefail

RUN_DIR="$(mktemp -d)"
DB_PATH="${RUN_DIR}/okpcb.sqlite"
PORT=38127
BASE="http://127.0.0.1:${PORT}/api/v1"
DATA="crates/api/tests/data/phase4"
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

# Create immutable assets.
test "$(
  curl -sS -o "${RUN_DIR}/footprint.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/footprint-board-demo-v1.json" \
    "${BASE}/footprints"
)" = "201"

test "$(
  curl -sS -o "${RUN_DIR}/part-type.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${DATA}/part-type-board-demo-v1.json" \
    "${BASE}/part-types"
)" = "201"

PT_DIGEST="$(
  python3 -c \
    'import json,sys; print(json.load(open(sys.argv[1]))["digest"])' \
    "${DATA}/part-type-board-demo-v1.json"
)"

# Create project.
test "$(
  curl -sS -o "${RUN_DIR}/project.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    -d '{"name":"Phase 4 board smoke"}' \
    "${BASE}/projects"
)" = "201"

PROJECT_ID="$(
  python3 -c \
    'import json,sys; print(json.load(sys.stdin)["id"])' \
    <"${RUN_DIR}/project.json"
)"

# Build board and place a part atomically.
cat >"${RUN_DIR}/build-board.json" <<JSON
{
  "op_id": "op_phase4_build_1",
  "author": "curl:phase4",
  "expected_revision": 0,
  "strict_drc": true,
  "operations": [
    {
      "type": "add_part",
      "part": {
        "id": "part_u1",
        "reference": "U1",
        "value": "BOARD_DEMO",
        "part_type": {
          "id": "pt_phase4_board_demo",
          "version": 1,
          "digest": "${PT_DIGEST}"
        },
        "package_variant_id": "demo"
      }
    },
    {
      "type": "set_outline",
      "outline": {
        "contours": [
          {
            "id": "outer",
            "kind": "outer",
            "start": {"x_um":0,"y_um":0},
            "segments": [
              {"kind":"line","to":{"x_um":40000,"y_um":0}},
              {"kind":"line","to":{"x_um":40000,"y_um":30000}},
              {"kind":"line","to":{"x_um":0,"y_um":30000}},
              {"kind":"line","to":{"x_um":0,"y_um":0}}
            ]
          },
          {
            "id": "cutout",
            "kind": "cutout",
            "start": {"x_um":5000,"y_um":5000},
            "segments": [
              {"kind":"line","to":{"x_um":7000,"y_um":5000}},
              {"kind":"line","to":{"x_um":7000,"y_um":7000}},
              {"kind":"line","to":{"x_um":5000,"y_um":7000}},
              {"kind":"line","to":{"x_um":5000,"y_um":5000}}
            ]
          }
        ]
      }
    },
    {
      "type": "set_stackup",
      "stackup": {
        "board_thickness_um": 1600,
        "layers": [
          {"name":"F.Cu","kind":"copper","thickness_um":35},
          {"name":"In1.Cu","kind":"copper","thickness_um":35},
          {"name":"In2.Cu","kind":"copper","thickness_um":35},
          {"name":"B.Cu","kind":"copper","thickness_um":35}
        ]
      }
    },
    {
      "type": "set_rules",
      "rules": {
        "copper": {
          "min_track_width_um":200,
          "min_clearance_um":200,
          "min_edge_clearance_um":250,
          "min_region_width_um":200
        },
        "vias": {
          "min_diameter_um":600,
          "min_drill_um":300,
          "min_annular_ring_um":150
        },
        "drills": {
          "min_pth_drill_um":300,
          "min_npth_drill_um":500,
          "min_slot_width_um":500,
          "min_hole_to_hole_um":250,
          "min_copper_to_hole_um":200,
          "min_hole_to_edge_um":300
        },
        "mask": {
          "min_sliver_um":100,
          "min_expansion_um":0
        },
        "silk": {
          "min_width_um":100,
          "min_clearance_to_mask_um":100
        },
        "placement": {
          "courtyard_clearance_um":200,
          "component_to_edge_um":250
        }
      }
    },
    {
      "type": "place_part",
      "part_id": "part_u1",
      "position": {"x_um":20000,"y_um":15000},
      "rotation_mdeg": 0,
      "side": "F"
    }
  ]
}
JSON

test "$(
  curl -sS -o "${RUN_DIR}/build-result.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/build-board.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)" = "200"

# Verify board read model.
curl -sS "${BASE}/projects/${PROJECT_ID}/board" \
  >"${RUN_DIR}/board-front.json"

python3 - "${RUN_DIR}/board-front.json" <<'PY'
import json, sys
v = json.load(open(sys.argv[1]))
assert v["revision"] == 1
assert [x["name"] for x in v["board"]["stackup"]["layers"]] == [
    "F.Cu", "In1.Cu", "In2.Cu", "B.Cu"
]
assert v["board"]["placements"] == [{
    "part_id": "part_u1",
    "position": {"x_um": 20000, "y_um": 15000},
    "rotation_mdeg": 0,
    "side": "F",
}]
PY

# Render front board.
curl -sS -D "${RUN_DIR}/front.headers" \
  "${BASE}/projects/${PROJECT_ID}/render/board.svg" \
  >"${RUN_DIR}/front.svg"

tr -d '\r' <"${RUN_DIR}/front.headers" \
  | grep -iq '^content-type: image/svg+xml$'

python3 - "${RUN_DIR}/front.svg" <<'PY'
import sys
import xml.etree.ElementTree as ET
root = ET.parse(sys.argv[1]).getroot()
ids = [e.attrib["id"] for e in root.iter() if "id" in e.attrib]
assert len(ids) == len(set(ids))
assert root.attrib["data-revision"] == "1"
assert root.attrib["data-linear-unit"] == "um"
PY

# Move, absolutely rotate, and flip.
cat >"${RUN_DIR}/flip.json" <<JSON
{
  "op_id": "op_phase4_flip_2",
  "author": "curl:phase4",
  "expected_revision": 1,
  "strict_drc": true,
  "operations": [
    {
      "type": "move_part",
      "part_id": "part_u1",
      "position": {"x_um":18000,"y_um":14000}
    },
    {
      "type": "rotate_part",
      "part_id": "part_u1",
      "rotation_mdeg": -90000
    },
    {
      "type": "flip_part",
      "part_id": "part_u1",
      "side": "B"
    }
  ]
}
JSON

test "$(
  curl -sS -o "${RUN_DIR}/flip-result.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/flip.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)" = "200"

curl -sS "${BASE}/projects/${PROJECT_ID}/board" \
  >"${RUN_DIR}/board-back.json"

python3 - "${RUN_DIR}/board-back.json" <<'PY'
import json, sys
v = json.load(open(sys.argv[1]))
p = v["board"]["placements"][0]
assert v["revision"] == 2
assert p["position"] == {"x_um": 18000, "y_um": 14000}
assert p["rotation_mdeg"] == 270000
assert p["side"] == "B"
PY

curl -sS "${BASE}/projects/${PROJECT_ID}/render/board.svg" \
  >"${RUN_DIR}/back.svg"

cmp -s "${RUN_DIR}/front.svg" "${RUN_DIR}/back.svg" && exit 1

# Open contour must fail and leave revision unchanged.
cat >"${RUN_DIR}/bad-outline.json" <<JSON
{
  "op_id": "op_phase4_bad_outline",
  "author": "curl:phase4",
  "expected_revision": 2,
  "strict_drc": false,
  "operations": [{
    "type": "set_outline",
    "outline": {
      "contours": [{
        "id": "outer",
        "kind": "outer",
        "start": {"x_um":0,"y_um":0},
        "segments": [
          {"kind":"line","to":{"x_um":10000,"y_um":0}},
          {"kind":"line","to":{"x_um":10000,"y_um":10000}},
          {"kind":"line","to":{"x_um":0,"y_um":10000}},
          {"kind":"line","to":{"x_um":0,"y_um":1}}
        ]
      }]
    }
  }]
}
JSON

test "$(
  curl -sS -o "${RUN_DIR}/bad-outline-response.json" -w '%{http_code}' \
    -X POST \
    -H 'Content-Type: application/json' \
    --data-binary "@${RUN_DIR}/bad-outline.json" \
    "${BASE}/projects/${PROJECT_ID}/ops"
)" = "422"

python3 - "${RUN_DIR}/bad-outline-response.json" <<'PY'
import json, sys
v = json.load(open(sys.argv[1]))
assert v["error"]["code"] == "SEMANTIC_INVALID"
assert v["error"]["path"] == "/operations/0/outline/contours/0"
PY

# Dry-run unplace reports revision 3 but persists nothing.
cat >"${RUN_DIR}/dry-unplace.json" <<JSON
{
  "op_id": "op_phase4_dry_unplace",
  "author": "curl:phase4",
  "expected_revision": 2,
  "strict_drc": false,
  "operations": [{
    "type": "unplace_part",
    "part_id": "part_u1"
  }]
}
JSON

curl -sS \
  -X POST \
  -H 'Content-Type: application/json' \
  --data-binary "@${RUN_DIR}/dry-unplace.json" \
  "${BASE}/projects/${PROJECT_ID}/ops/validate" \
  >"${RUN_DIR}/dry-unplace-result.json"

python3 - "${RUN_DIR}/dry-unplace-result.json" <<'PY'
import json, sys
v = json.load(open(sys.argv[1]))
assert v["previous_revision"] == 2
assert v["revision"] == 3
assert v["persisted"] is False
PY

# Restart and prove byte-identical projection.
kill "${SERVER_PID}"
wait "${SERVER_PID}" || true
SERVER_PID=""
start_server

curl -sS "${BASE}/projects/${PROJECT_ID}/render/board.svg" \
  >"${RUN_DIR}/back-after-restart.svg"

cmp "${RUN_DIR}/back.svg" "${RUN_DIR}/back-after-restart.svg"

curl -sS "${BASE}/projects/${PROJECT_ID}/board" \
  >"${RUN_DIR}/board-after-restart.json"

cmp "${RUN_DIR}/board-back.json" "${RUN_DIR}/board-after-restart.json"
```

---

## 16. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Current checkout is not completed Phase 3 | Hard baseline gate; no Phase 4 coding on the moving tree |
| Frozen graphic-layer contract cannot express DESIGN behavior | Separate approved contract repair or explicit no-go |
| Legacy build-item-4 fixtures encode incorrect geometry | Reconcile before enabling capabilities; never special-case IDs |
| Q32 overflow in nested transforms | Checked `i128`, two-stage APIs, boundary tests |
| Native trig differs across platforms | Fixed CORDIC for inverse/sweep math; pinned Q32 vectors |
| Odd pad sizes lose half-micrometre extents | Rational/Q32 support bounds with outward rounding |
| Roundrect uses rectangle bounds incorrectly | Analytical rounded-rectangle support-function tests |
| Oval is treated as an ellipse | Explicit capsule centerline plus circular caps |
| Polygon offset changes across dependency versions | Pin exact version, wrap it, canonicalize output, golden vectors |
| Arc flattening misses a narrow crossing | Fixed `0.25 um` policy plus conservative touch halo and rejection tests |
| Arc flattening causes memory blow-up | Per-arc and per-request vertex limits |
| Back placement reverses PTH layers | Span expansion is physical and independent of side |
| Override is applied before side resolution | Resolve selectors first; mutation sentinel |
| NPTH accidentally becomes conductive | Separate drill/material model; connectivity flag always false |
| Absolute layers flip | Typed resolver and frozen absolute-layer fixtures |
| Placement outside board is blocked structurally | Commit and report placement diagnostic |
| Placement errors accidentally trigger strict DRC | Keep them in `checks.placement`; explicit strict test |
| Asset migration invalidates a placement | Re-resolve candidate footprint before committing migration |
| SVG Y inversion reverses arcs/text | Explicit coordinate conversion and golden front/back SVG |
| SVG output depends on input array order | Sort every ID-keyed render collection |
| XML injection or colliding IDs | Base64url DOM tokens plus complete escaping and parser tests |
| System fonts alter golden output | Golden pins SVG bytes only; `textLength` fixes declared layout |
| Phase 4 drifts into routing | Routing copper groups remain absent/reserved; Phase 5 operations stay deferred |

---

## 17. Definition of done for reviewer sign-off

Kimi K3 signs off only after:

1. the complete Cargo chain in §14 passes twice from a clean Phase 3 baseline plus Phase 4 changes;
2. the curl chain in §15 passes before and after a server restart;
3. all frozen and private fixtures pass;
4. every named mutant is killed by its designated fixture;
5. SVG bytes, hashes, IDs, ordering, and viewBox are pinned;
6. no approved contract/golden baseline changed inside the Phase 4 implementation series;
7. no ignored tests, snapshot-blessing command, floating persisted geometry, or deferred phase work remains.
