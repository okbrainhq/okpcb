# Phase 1 Implementation Plan

Phase 1 covers only DESIGN.md §9 items **0 — Freeze contracts** and **1 — Conformance fixture harness**. It must not add Axum, Tokio, rusqlite, persistence, HTTP handlers, rendering, DRC, spatial indexing, or fabrication exporters.

The repository currently contains `DESIGN.md`, research data, and golden references only. The local host currently has no `cargo`/`rustc`, so toolchain bootstrap is an explicit prerequisite. Pin Rust **1.97.0**, officially released July 9, 2026: <https://blog.rust-lang.org/2026/07/09/Rust-1.97.0/>.

---

## 1. Exact Repository Scaffolding

```text
.
├── .cargo/
│   └── config.toml
├── .github/
│   └── workflows/
│       └── phase1.yml
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── DESIGN.md
│
├── spec/
│   └── v1/
│       ├── README.md
│       ├── semantics.md
│       ├── openapi.yaml
│       ├── schema-catalog.json
│       ├── schemas/
│       │   ├── common.schema.json
│       │   ├── layers.schema.json
│       │   ├── geometry.schema.json
│       │   ├── assets.schema.json
│       │   ├── footprint.schema.json
│       │   ├── package-binding.schema.json
│       │   ├── part-type.schema.json
│       │   ├── circuit.schema.json
│       │   ├── rules.schema.json
│       │   ├── copper.schema.json
│       │   ├── board.schema.json
│       │   ├── fab.schema.json
│       │   ├── project-snapshot.schema.json
│       │   ├── operations.schema.json
│       │   ├── operation-envelope.schema.json
│       │   ├── operation-result.schema.json
│       │   ├── checks-envelope.schema.json
│       │   ├── connectivity.schema.json
│       │   ├── ratsnest.schema.json
│       │   ├── spatial.schema.json
│       │   ├── clearance.schema.json
│       │   ├── candidate-check.schema.json
│       │   ├── read-models.schema.json
│       │   ├── api-lifecycle.schema.json
│       │   └── conformance-fixture.schema.json
│       └── examples/
│           ├── valid/
│           │   ├── project-empty.json
│           │   ├── project-populated.json
│           │   ├── part-type.json
│           │   ├── footprint.json
│           │   ├── operation-envelope.json
│           │   ├── checks-envelope.json
│           │   ├── spatial-response.json
│           │   └── clearance-response.json
│           └── invalid/
│               ├── fractional-coordinate.json
│               ├── unknown-property.json
│               ├── invalid-asset-digest.json
│               ├── invalid-angle.json
│               └── unresolved-pin-map.json
│
├── crates/
│   ├── contracts/
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── catalog.rs
│   │   │   ├── canonical_json.rs
│   │   │   ├── error.rs
│   │   │   └── validator.rs
│   │   └── tests/
│   │       ├── schema_meta.rs
│   │       ├── schema_refs.rs
│   │       ├── examples.rs
│   │       ├── openapi.rs
│   │       └── asset_digest.rs
│   │
│   ├── core/
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── angle.rs
│   │   │   ├── layer.rs
│   │   │   ├── transform.rs
│   │   │   └── units.rs
│   │   └── tests/
│   │       ├── angle_contract.rs
│   │       ├── layer_contract.rs
│   │       └── transform_contract.rs
│   │
│   └── conformance/
│       ├── Cargo.toml
│       ├── src/
│       │   ├── lib.rs
│       │   ├── case.rs
│       │   ├── compare.rs
│       │   ├── discover.rs
│       │   ├── report.rs
│       │   ├── runner.rs
│       │   ├── target.rs
│       │   └── bin/
│       │       └── okpcb-conformance.rs
│       └── tests/
│           ├── fixture_catalog.rs
│           ├── fixture_schema.rs
│           ├── harness_self_test.rs
│           ├── mutation_sentinels.rs
│           ├── phase1_core.rs
│           └── support/
│               ├── mod.rs
│               └── mutants.rs
│
└── fixtures/
    └── v1/
        ├── manifest.json
        ├── transforms/
        ├── layers/
        ├── pads/
        ├── drills/
        ├── bindings/
        ├── connectivity/
        ├── outlines/
        ├── invalid/
        └── roundtrip/
```

### 1.1 Root-file decisions

- **`Cargo.toml`**
  - Workspace members: exactly `contracts`, `core`, and `conformance`.
  - `resolver = "3"`.
  - Workspace edition: `2024`.
  - Workspace `rust-version = "1.97"`.
  - Centralized dependencies and lint policy.
  - `unsafe_code = "forbid"` for all three crates.
- **`Cargo.lock`** is committed because the workspace contains the conformance CLI.
- **`rust-toolchain.toml`**
  - Channel `1.97.0`.
  - Profile `minimal`.
  - Components `rustfmt`, `clippy`.
- **`.cargo/config.toml`**
  - Aliases only: `phase1-test`, `conformance-validate`, `conformance-self-test`.
  - No platform-specific linker configuration.
- **`.gitignore`**
  - Preserve `dist`.
  - Add `/target`, local conformance reports, editor/OS files.
  - Do not ignore `Cargo.lock`, specifications, fixtures, or expected output.
- **`.github/workflows/phase1.yml`**
  - Toolchain install, format, Clippy, workspace tests, fixture validation, mutation-sentinel self-test.
  - No database, browser, Node, or external-service jobs.

### 1.2 Crate boundaries

- **`okpcb-contracts`**
  - Loads schemas from the checked-in catalog.
  - Resolves all `$ref` values offline.
  - Validates JSON without importing kernel behavior.
  - Implements canonical JSON and asset-digest checking.
- **`okpcb-core`**
  - Phase 1 contains only unit, angle, transform, and layer-resolution primitives.
  - It remains deterministic and has no I/O.
  - Pad geometry, connectivity, DRC, spatial indexing, persistence, and exporting remain later phases.
- **`okpcb-conformance`**
  - Discovers fixtures, validates them, invokes a capability target, compares exact results, and emits machine-readable reports.
  - Owns the CLI.
  - Depends on `contracts`; its Phase 1 core adapter also depends on `core`.

---

## 2. `spec/v1` Contract Artifacts

### 2.1 Normative hierarchy and global rules

1. `DESIGN.md` remains product intent and architecture.
2. `spec/v1/openapi.yaml` is normative for HTTP paths, parameters, status codes, headers, and media types.
3. JSON Schemas are normative for JSON payload structure.
4. `semantics.md` is normative for invariants JSON Schema cannot express.
5. Fixtures are executable examples of those rules.
6. A conflict must be fixed in the same PR across all affected artifacts; implementations must not silently choose one.

#### Versions

- OpenAPI: **3.1.0**.
- JSON Schema dialect: **2020-12**.
- API base: `/api/v1`.
- Schema URI base: `https://okpcb.dev/spec/v1/schemas/`.
- Project `schema_version`: integer constant **2**, matching the agreed `DESIGN.md` snapshot.
- Asset `version`: independent positive integer.
- Fixture `fixture_version`: integer constant **1**.
- Breaking payload changes require `spec/v2`; do not weaken v1 schemas in place.

#### JSON-wide conventions

- Every object declares `additionalProperties: false`; union roots use `unevaluatedProperties: false`.
- Every listed field is required unless explicitly typed as nullable.
- Omission and `null` are not interchangeable.
- Canonical output contains no floating-point numbers.
- API input coordinates must be lexical JSON integer tokens; reject `1.0`, `1e3`, `NaN`, or strings.
- Internally, all `*_um`, `*_um2`, and `*_mdeg` fields use Rust `i64`.
- Canonical object-key order follows RFC 8785 canonical JSON.
- ID-keyed arrays are sorted lexicographically by ID in kernel output.
- Geometric order is preserved for stackup layers, path segments, contour segments, and ring vertices.
- Unknown enum values are rejected in v1.

#### Common scalar limits

| Type | Contract |
|---|---|
| `StableId` | String, 1–128 chars, `^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$`; opaque and case-sensitive |
| `PinNumber`, `PadNumber` | String, 1–32 chars, `^[A-Za-z0-9][A-Za-z0-9._+-]{0,31}$` |
| `Reference` | String, 1–64 chars, `^[A-Za-z][A-Za-z0-9._-]{0,63}$` |
| `Name` | Trimmed UTF-8 string, 1–256 chars |
| `Digest` | Lowercase `sha256:` plus exactly 64 lowercase hexadecimal digits |
| `AssetVersion` | Integer `1..2_147_483_647` |
| `Revision` | Integer `0..9_007_199_254_740_991` |
| `CoordinateUm` | Integer `-1_000_000_000..1_000_000_000` |
| `PositiveLengthUm` | Integer `1..1_000_000_000` |
| `NonNegativeLengthUm` | Integer `0..1_000_000_000` |
| `ExpansionUm` | Integer `-1_000_000_000..1_000_000_000`; expanded geometry must remain positive |
| `NormalizedAngleMdeg` | Integer `0..359_999` |
| `SignedOffsetMdeg` | Integer `-180_000..179_999` |
| `RawAngleMdeg` | Signed integer within JSON-safe range; accepted only by mutation inputs and then normalized |

Base IDs exclude `:` so derived object references remain unambiguous.

### 2.2 Complete JSON Schema file inventory

| File | Normative contents |
|---|---|
| `common.schema.json` | Scalars above; `PointUm`, `SizeUm`, `BoundsUm`, `AssetRef`, `PinRef`, `ObjectRef`, revision/count types |
| `layers.schema.json` | Physical layers, surface layers, user layers, side-relative selectors, copper-layer patterns, and valid stackup sequences |
| `geometry.schema.json` | Lines, arcs, rings, polygons, pad shapes, graphics, paths, outline contours, geometric-validity vocabulary |
| `assets.schema.json` | Immutable asset envelope and asset-digest semantics |
| `footprint.schema.json` | Footprint, pad, drill, layer-stack, mask/paste, graphics, courtyard contracts |
| `package-binding.schema.json` | Package variant ID, pinned footprint reference, explicit pin-to-pad map |
| `part-type.schema.json` | Immutable logical part type, pins, symbol units, embedded package variants |
| `circuit.schema.json` | Part instances, nets, no-connects, net classes, and referential invariants |
| `rules.schema.json` | Global copper, via, drill, mask, silk, and placement rules |
| `copper.schema.json` | Trace, via, zone-intent, and conductive-region shapes |
| `board.schema.json` | Outline, stackup, placement, copper, and nullable rules |
| `fab.schema.json` | Per-part assembly state and export profile |
| `project-snapshot.schema.json` | Complete materialized project document |
| `operations.schema.json` | Discriminated union of every v1 domain operation |
| `operation-envelope.schema.json` | Atomic/idempotent operation-batch request |
| `operation-result.schema.json` | Commit/dry-run result and diagnostic delta |
| `checks-envelope.schema.json` | Diagnostic, ERC, placement, DRC, route, and fab sections |
| `connectivity.schema.json` | Per-net geometric components and unresolved endpoints |
| `ratsnest.schema.json` | Derived deterministic airwire response |
| `spatial.schema.json` | Normalized spatial query and response object records |
| `clearance.schema.json` | Point/polyline probe and nearest-obstacle response |
| `candidate-check.schema.json` | Proposed-copper request and collision/check response |
| `read-models.schema.json` | `/parts`, `/nets`, `/board`, and `/copper` response wrappers |
| `api-lifecycle.schema.json` | Project creation, history, lease, and structured-error payloads |
| `conformance-fixture.schema.json` | Fixture envelope, capability-specific input, success/error expectations |

`schema-catalog.json` maps every canonical `$id` to a repository-relative path. Runtime tests must prove that schema validation needs no network.

### 2.3 Common geometry contract

#### Points and bounds

- `PointUm`: `{x_um, y_um}`.
- Arrays such as `[x, y]` from illustrative `DESIGN.md` snippets are not accepted by the normative v1 schemas.
- `SizeUm`: `{w_um, h_um}`, both positive.
- `BoundsUm`: `{min_x_um, min_y_um, max_x_um, max_y_um}` with `min <= max`.
- Bounds are the smallest integer envelope containing the geometry:
  - Lower exact fractional limits are floored.
  - Upper exact fractional limits are ceiled.

#### Path segments

- Line segment:
  - `kind: "line"`
  - `to: PointUm`
- Arc segment:
  - `kind: "arc"`
  - `to: PointUm`
  - `center: PointUm`
  - `direction: "cw" | "ccw"`
- The path owner supplies `start`.
- Arc start and end must differ.
- Start and end must have exactly equal squared integer distance from `center`.
- Full circles use the circle primitive, not an arc with identical endpoints.
- Zero-length lines are invalid.

#### Rings and polygons

- A ring is an array of at least three distinct `PointUm` values.
- Closing point is implicit; repeating the first point at the end is invalid.
- Rings must be simple: no self-intersection, self-touch, duplicate edges, or zero-area edges.
- Canonical winding:
  - Outer ring: counter-clockwise.
  - Hole rings: clockwise.
- A polygon is `{rings: [outer, hole1, ...]}`.
- Holes must be strictly inside the outer ring and may not overlap or touch one another.
- Closed-set semantics apply: polygon boundaries are part of the geometry.

#### Pad shapes

Discriminated union:

- Circle: `kind: "circle"`, `diameter_um`.
- Rectangle: `kind: "rect"`, `size`.
- Round rectangle: `kind: "roundrect"`, `size`, `radius_um`.
  - `0 < radius_um <= min(w_um, h_um) / 2`.
- Oval: `kind: "oval"`, `size`.
  - Capsule major axis is the larger size axis.
- Polygon: `kind: "polygon"`, `rings`.
  - Coordinates are pad-local around the pad center.

#### Graphics

Every graphic has `id`, `kind`, and `layer`.

- `line`: `from`, `to`, `width_um`.
- `arc`: `from`, `to`, `center`, `direction`, `width_um`.
- `polygon`: `rings`, `filled`, `width_um`; width is null when filled.
- `rect`: `center`, `size`, `rotation_mdeg`, `filled`, `width_um`.
- `circle`: `center`, `radius_um`, `filled`, `width_um`.
- `text`: `at`, `text`, `font_size:{w_um,h_um}`, `stroke_width_um`, `rotation_mdeg`, `mirrored`, `horizontal_justify`, `vertical_justify`.
- Text-justification enums:
  - Horizontal: `left`, `center`, `right`.
  - Vertical: `bottom`, `middle`, `top`.

### 2.4 Layer contract

#### Physical board layers

- Copper:
  - `F.Cu`
  - `In1.Cu`
  - `In2.Cu`
  - `B.Cu`
- Surface:
  - `F.Mask`, `B.Mask`
  - `F.Paste`, `B.Paste`
  - `F.SilkS`, `B.SilkS`
  - `F.Fab`, `B.Fab`
  - `F.CrtYd`, `B.CrtYd`
- Non-side layers:
  - `Edge.Cuts`
  - `User.Drawings`
  - `User.Comments`

#### Side-relative footprint selectors

- `*.Cu`
- `*.Mask`
- `*.Paste`
- `*.SilkS`
- `*.Fab`
- `*.CrtYd`

Copper objects stored in a project—traces, vias, regions, and zone intents—must always use absolute physical copper-layer names. Relative selectors are legal only inside footprint assets.

#### Stackup sequences

A non-empty v1 stackup has 2–4 copper layers ordered from front to back:

- 2-layer: `F.Cu`, `B.Cu`
- 3-layer: `F.Cu`, `In1.Cu`, `B.Cu`
- 4-layer: `F.Cu`, `In1.Cu`, `In2.Cu`, `B.Cu`

No gaps or alternate inner-layer naming are accepted.

### 2.5 Immutable assets

#### `AssetRef`

Fields:

- `id: StableId`
- `version: AssetVersion`
- `digest: Digest`

#### Asset digest

- SHA-256 over RFC 8785 canonical JSON of the complete asset with the top-level `digest` property omitted.
- Lowercase hexadecimal output.
- `(id, version)` is the human-facing immutable identity.
- `digest` verifies exact content.
- Reusing `(id, version)` with different canonical content is a conflict.
- Asset schemas can validate digest syntax; `okpcb-contracts` validates digest value.

### 2.6 Project snapshot

Exact fields:

- `id: StableId`
- `schema_version: 2`
- `revision: Revision`
- `name: Name`
- `coordinate_system: CoordinateSystem`
- `circuit: Circuit`
- `board: Board`
- `fab: Fab`

`CoordinateSystem` contains constants:

- `linear_unit: "um"`
- `angle_unit: "mdeg"`
- `x_axis: "right"`
- `y_axis: "up"`
- `positive_rotation: "counter_clockwise_front_view"`
- `bottom_transform: "mirror_local_x_then_rotate"`

No operation history, leases, timestamps, derived checks, render state, or connectivity projections are embedded.

### 2.7 Circuit schema

#### Circuit fields

- `parts: CircuitPart[]`
- `nets: Net[]`
- `no_connects: PinRef[]`
- `net_classes: NetClass[]`

All arrays are required and may be empty.

#### Circuit part

- `id: StableId`
- `reference: Reference`
- `value: string`, 0–256 chars
- `part_type: AssetRef`
- `package_variant_id: StableId`

Invariants:

- Part IDs unique.
- References unique and case-sensitive.
- Part type and package variant must resolve.
- A project does not duplicate the part type's pin declarations.

#### Pin reference

- `part_id: StableId`
- `pin_number: PinNumber`

#### Net

- `id: StableId`
- `name: Name`
- `net_class_id: StableId`
- `pins: PinRef[]`, at least one, unique by `(part_id, pin_number)`

Invariants:

- Net IDs and names unique.
- Each referenced part/pin exists.
- One pin may belong to at most one net.
- A pin may not appear in both a net and `no_connects`.

#### No-connect

- Exact `PinRef`.
- Unique.
- Means intentionally open; it does not create a net or physical pad connection.

#### Net class

- `id: StableId`
- `track_width_um: PositiveLengthUm`
- `clearance_um: NonNegativeLengthUm`
- `via_diameter_um: PositiveLengthUm`
- `via_drill_um: PositiveLengthUm`
- `layer_preference: PhysicalCopperLayer[]`, unique

Invariants:

- Via diameter must exceed via drill.
- Every net's class resolves.
- Required trace width is the greater of global minimum and class width.
- Clearance between two nets is the maximum of the global minimum and both net-class clearances.

### 2.8 Part type and package binding

#### Part type

Fields:

- `id`
- `version`
- `digest`
- `name`
- `manufacturer: string | null`, maximum 256 chars
- `pins: Pin[]`, at least one
- `symbol_units: SymbolUnit[]`, at least one
- `package_variants: PackageBinding[]`, at least one

#### Pin

- `number: PinNumber`
- `name: string`, 0–128 chars
- `type` enum:
  - `passive`
  - `input`
  - `output`
  - `bidirectional`
  - `tri_state`
  - `power_in`
  - `power_out`
  - `open_collector`
  - `open_emitter`
  - `unspecified`

Pin numbers must be unique.

#### Symbol unit

- `id: StableId`
- `name: string | null`
- `pin_numbers: PinNumber[]`, non-empty and unique

Every declared pin must occur in exactly one symbol unit in v1.

#### Package binding

A package binding is embedded in the immutable part type; it is not independently addressable by HTTP in v1.

Fields:

- `id: StableId`
- `name: string | null`
- `footprint: AssetRef`
- `pin_pad_map: PinPadMap[]`

`PinPadMap`:

- `pin_number: PinNumber`
- `pad_numbers: PadNumber[]`, at least one, unique

Invariants:

- Each mapped pin exists in the parent part type.
- Each mapped pad exists in the pinned footprint.
- A pin occurs at most once in the map.
- A pad number maps to at most one logical pin.
- Pin and pad number equality is never assumed.
- Pads omitted from the map are mechanical, thermal, or otherwise non-logical.
- Any pin used by a project net must resolve to at least one conductive pad.
- One pin mapping to several pads does not imply those pads geometrically touch.

### 2.9 Footprint schema

#### Footprint

Fields:

- `id`
- `version`
- `digest`
- `name`
- `origin: PointUm`
- `pads: Pad[]`
- `graphics: Graphic[]`
- `courtyard: PolygonUm | null`

Pad numbers and graphic IDs must be unique.

#### Pad

Fields:

- `number: PadNumber`
- `kind: "smd" | "pth" | "npth"`
- `at: PointUm`
- `rotation_mdeg: NormalizedAngleMdeg`
- `shape: PadShape`
- `copper: PadCopper | null`
- `mask_layers: FootprintMaskLayer[]`
- `paste_layers: FootprintPasteLayer[]`
- `mask_expansion_um: ExpansionUm`
- `paste_expansion_um: ExpansionUm`
- `layer_shape_overrides: LayerShapeOverride[]`
- `drill: Drill | null`
- `zone_connect: "inherit" | "solid" | "thermal" | "none"`
- `thermal: ThermalOverride | null`

The normative contract deliberately replaces the illustrative single `layers` array with explicit copper/mask/paste fields, avoiding ambiguity between side-relative surface copper and through-hole spans.

#### Pad copper

Discriminated union:

- Surface:
  - `mode: "surface"`
  - `layer: "*.Cu" | "F.Cu" | "B.Cu"`
- Through:
  - `mode: "span"`
  - `from_layer: "F.Cu"`
  - `to_layer: "B.Cu"`

Rules:

- SMD: surface copper required; drill null.
- PTH: through copper and drill required.
- NPTH: copper null and drill required.
- Through mode expands to every stackup copper layer between its endpoints.
- Back placement never reverses a through span.

#### Mask/paste layers

- Mask selectors: `*.Mask`, `F.Mask`, `B.Mask`.
- Paste selectors: `*.Paste`, `F.Paste`, `B.Paste`.
- Empty `paste_layers` means no paste aperture.
- SMD paste is permitted.
- PTH and NPTH paste arrays must be empty.
- Expansion is applied to the corresponding nominal shape.
- Resulting aperture geometry must remain non-empty.

#### Per-layer shape overrides

Each entry:

- `layer`: a selected relative or absolute copper/mask/paste layer
- `shape: PadShape`

The layer must also be present in the pad's resolved layer set. Overrides are applied after side resolution.

#### Drills

Round drill:

- `kind: "round"`
- `diameter_um: PositiveLengthUm`
- `offset: PointUm`

Slot:

- `kind: "slot"`
- `length_um: PositiveLengthUm`
- `width_um: PositiveLengthUm`
- `rotation_mdeg: NormalizedAngleMdeg`
- `offset: PointUm`

Slot semantics:

- `length_um >= width_um`.
- Length is the complete capsule extent.
- Width is the capsule diameter.
- At zero rotation, the major axis is local +X.
- Centerline endpoint displacement is `(length - width) / 2`.
- PTH drills are plated; NPTH drills are not.
- Drill offset and rotation are relative to the pad's local axes.

#### Thermal override

Fields:

- `spoke_count: integer 2..8`
- `spoke_width_um: PositiveLengthUm`
- `gap_um: NonNegativeLengthUm`
- `angle_offset_mdeg: NormalizedAngleMdeg`

It is non-null only when `zone_connect` is `thermal`.

### 2.10 Board and copper

#### Board

Fields:

- `outline: BoardOutline`
- `stackup: Stackup`
- `placements: Placement[]`
- `copper: Copper`
- `rules: RuleSet | null`

A newly created empty project may contain:

- Empty outline.
- Empty stackup.
- Empty placements and copper.
- Null rules.

Before placing a part or adding copper, outline, stackup, and rules must be complete.

#### Board outline

- `contours: OutlineContour[]`
- Empty is legal only for an incomplete project.
- A completed outline contains exactly one `outer` contour and zero or more `cutout` contours.

Contour:

- `id: StableId`
- `kind: "outer" | "cutout"`
- `start: PointUm`
- `segments: LineOrArcSegment[]`, non-empty

The final segment endpoint must equal `start`. Cutouts must be strictly inside the outer contour and may not touch or overlap it.

#### Stackup

- `board_thickness_um: PositiveLengthUm`
- `layers: StackupLayer[]`

Layer:

- `name: PhysicalCopperLayer`
- `kind: "copper"`
- `thickness_um: PositiveLengthUm`

Layer order and naming follow §2.4. Board thickness must be at least the sum of copper thicknesses.

#### Placement

- `part_id: StableId`
- `position: PointUm`
- `rotation_mdeg: NormalizedAngleMdeg`
- `side: "F" | "B"`

Exactly zero or one placement per circuit part.

#### Copper root

- `traces: Trace[]`
- `vias: Via[]`
- `zone_intents: ZoneIntent[]`
- `regions: ConductiveRegion[]`

IDs are unique across all four collections, not merely within each collection.

#### Trace

- `id`
- `net_id`
- `layer: PhysicalCopperLayer`
- `width_um`
- `start: PointUm`
- `path: LineOrArcSegment[]`, non-empty

Trace copper is the closed stroke using round caps and round joins. A path may not contain a zero-length segment.

#### Via

- `id`
- `net_id`
- `position: PointUm`
- `diameter_um`
- `drill_um`
- `span`: fixed two-element tuple `["F.Cu", "B.Cu"]`

V1 supports through vias only. Annular copper exists on every stackup copper layer in the span, and the plated barrel connects those annuli.

#### Zone intent

- `id`
- `net_id`
- `layer: PhysicalCopperLayer`
- `boundary: PolygonUm`
- `clearance_um: NonNegativeLengthUm`
- `priority: signed 32-bit integer`
- `thermal`:
  - Solid: `{mode: "solid"}`
  - Thermal: `{mode, spoke_count, spoke_width_um, gap_um, angle_offset_mdeg}`

Zone intent is metadata and is never conductive.

#### Conductive region

- `id`
- `zone_intent_id: StableId | null`
- `net_id`
- `layer: PhysicalCopperLayer`
- `rings: RingUm[]`

If `zone_intent_id` is non-null, its net and layer must match. Regions are final authored copper and participate in DRC, connectivity, rendering, and export.

#### Connectivity semantics

- Physical closed-set contact counts as connected, including exact boundary tangency.
- Same-layer conductive overlap connects pads, traces, via annuli, and regions.
- A via barrel connects its layer annuli.
- Crossing copper on different layers does not connect without a via/PTH barrel.
- Matching `net_id` values do not connect separated geometry.
- Different net IDs touching or overlapping produce a short.
- Zone intent contributes no conductive geometry.
- NPTH pads/drills never create electrical connectivity.

### 2.11 Rule schema

`RuleSet` has five required sections.

#### `copper`

- `min_track_width_um: PositiveLengthUm`
- `min_clearance_um: NonNegativeLengthUm`
- `min_edge_clearance_um: NonNegativeLengthUm`
- `min_region_width_um: PositiveLengthUm`

#### `vias`

- `min_diameter_um: PositiveLengthUm`
- `min_drill_um: PositiveLengthUm`
- `min_annular_ring_um: NonNegativeLengthUm`

#### `drills`

- `min_pth_drill_um: PositiveLengthUm`
- `min_npth_drill_um: PositiveLengthUm`
- `min_slot_width_um: PositiveLengthUm`
- `min_hole_to_hole_um: NonNegativeLengthUm`
- `min_copper_to_hole_um: NonNegativeLengthUm`
- `min_hole_to_edge_um: NonNegativeLengthUm`

#### `mask`

- `min_sliver_um: NonNegativeLengthUm`
- `min_expansion_um: ExpansionUm`

#### `silk`

- `min_width_um: PositiveLengthUm`
- `min_clearance_to_mask_um: NonNegativeLengthUm`

#### `placement`

- `courtyard_clearance_um: NonNegativeLengthUm`
- `component_to_edge_um: NonNegativeLengthUm`

No implicit defaults belong in the JSON Schema. A create-project response may have null rules; the client must set a complete rule set before geometry operations.

### 2.12 Fab schema

#### Fab root

- `parts: FabPart[]`
- `profile: "jlcpcb"`

Exactly one `FabPart` exists for every circuit part. Adding a part creates the explicit default `{lcsc_part:null, dnp:false, rotation_offset_mdeg:0}`.

#### Fab part

- `part_id: StableId`
- `lcsc_part: null | string matching ^C[1-9][0-9]*$`
- `dnp: boolean`
- `rotation_offset_mdeg: SignedOffsetMdeg`

Offsets use signed canonical range `[-180000, 180000)` and are normalized into that range. Exported rotations are normalized to `[0, 360000)` after applying placement and offset.

### 2.13 Operation envelope and operations

#### Envelope

- `op_id: StableId`
- `author: string`, trimmed, 1–128 chars
- `expected_revision: Revision`
- `strict_drc: boolean`
- `operations: Operation[]`, 1–1024 entries

Semantics:

- Operations execute in array order.
- Preconditions are checked at each operation.
- Whole batch commits or rolls back.
- Identical `op_id` plus identical canonical envelope returns the original result.
- Same `op_id` with different canonical content returns `409 OP_ID_CONFLICT`.
- Stale revision returns `409 REVISION_CONFLICT`.
- Ordinary DRC failures commit unless `strict_drc` is true.
- Structural/schema/reference/geometry failure returns `422` and commits nothing.

#### Exact operation union

| Operation type | Payload |
|---|---|
| `set_project_name` | `name` |
| `add_part` | `part: CircuitPart` |
| `update_part` | `part_id`, `reference`, `value` |
| `remove_part` | `part_id` |
| `migrate_part_asset` | `part_id`, `part_type: AssetRef`, `package_variant_id` |
| `add_net` | `net: Net` |
| `update_net` | `net: Net`; existing ID must match |
| `remove_net` | `net_id` |
| `set_no_connect` | `pin: PinRef`, `present: boolean` |
| `add_net_class` | `net_class: NetClass` |
| `update_net_class` | `net_class: NetClass` |
| `remove_net_class` | `net_class_id` |
| `set_outline` | `outline: BoardOutline` |
| `set_stackup` | `stackup: Stackup` |
| `set_rules` | `rules: RuleSet` |
| `place_part` | `part_id`, `position`, `rotation_mdeg: RawAngleMdeg`, `side` |
| `move_part` | `part_id`, `position` |
| `rotate_part` | `part_id`, `rotation_mdeg: RawAngleMdeg` |
| `flip_part` | `part_id`, `side`; position and canonical placement rotation remain unchanged |
| `unplace_part` | `part_id` |
| `set_fab_part` | complete `FabPart` |
| `set_fab_profile` | `profile: "jlcpcb"` |
| `add_trace` | `trace: Trace` |
| `update_trace` | `trace: Trace` |
| `remove_trace` | `trace_id` |
| `add_via` | `via: Via` |
| `update_via` | `via: Via` |
| `remove_via` | `via_id` |
| `add_zone_intent` | `zone_intent: ZoneIntent` |
| `update_zone_intent` | `zone_intent: ZoneIntent` |
| `remove_zone_intent` | `zone_intent_id` |
| `add_region` | `region: ConductiveRegion` |
| `update_region` | `region: ConductiveRegion` |
| `remove_region` | `region_id` |

Remove operations never cascade. Dependents must be removed or changed earlier in the same batch.

#### Operation result

- `project_id`
- `op_id`
- `previous_revision`
- `revision`
- `persisted: boolean`
- `replayed: boolean`
- `results: OperationItemResult[]`
- `diagnostic_delta`

Item result:

- `index`
- `type`
- `object_ids: ObjectRef[]`

Diagnostic delta:

- `added: Diagnostic[]`
- `removed: DiagnosticId[]`

Dry-run sets `persisted: false`; successful commit sets `revision = previous_revision + 1`.

### 2.14 Checks envelope

#### Diagnostic

- `id: StableId`, deterministic from code, sorted objects, location, and measurements
- `code: string matching ^[A-Z][A-Z0-9_]{2,63}$`
- `objects: ObjectRef[]`, sorted and unique
- `location: null | {x_um, y_um, layer: PhysicalLayer | null}`
- `measurements: Measurement[]`
- `message: string`, human-facing only

Measurement:

- `name: StableId`
- `value: integer`
- `unit: "um" | "um2" | "mdeg" | "count"`

Clients act on code, object references, and measurements—not message text.

#### Checks root

- `project_id`
- `revision`
- `erc`
- `placement`
- `drc`
- `route`
- `fab`

ERC, placement, and DRC section:

- `status: "pass" | "warn" | "fail"`
- `errors: Diagnostic[]`
- `warnings: Diagnostic[]`

Status derivation:

- Errors present → `fail`.
- No errors and warnings present → `warn`.
- Both empty → `pass`.

Route section:

- `status: "complete" | "incomplete" | "fail"`
- `errors`
- `warnings`
- `unrouted_nets: StableId[]`
- `disconnected_components`: object mapping net ID to integer count ≥ 2
- `airwires: nonnegative integer`
- `via_count: nonnegative integer`
- `total_trace_um: NonNegativeLengthUm`

Fab section:

- `status`
- `errors`
- `warnings`
- `missing_lcsc: Reference[]`
- `dnp_parts: Reference[]`

### 2.15 Connectivity and ratsnest

#### Connectivity response

- `project_id`
- `revision`
- `net_id`
- `complete: boolean`
- `components: ConductiveComponent[]`
- `remaining_endpoints: PinRef[]`
- `shorts: ShortRecord[]`

Component:

- `id`: deterministic `cc_0001`, `cc_0002`, etc.
- `objects: ObjectRef[]`
- `pins: PinRef[]`
- `pads: ResolvedPadRef[]`

Component numbering is assigned after sorting components by their lexicographically smallest member object reference.

Short record:

- `component_id`
- `net_ids`, sorted, at least two
- `objects`
- `locations`

#### Ratsnest response

- `project_id`
- `revision`
- `airwires`
- Each airwire: `net_id`, `from`, `to`, `length_um`

Endpoints are exact resolved-pad locations. Pairing is deterministic: minimum-distance inter-component forest with lexicographic object-reference tie-breaking.

### 2.16 Spatial and clearance contracts

#### Spatial query

Normalized JSON shape:

- `bbox: BoundsUm`, with positive width and height
- `layers: PhysicalLayer[]`, non-empty and unique
- `kinds`: unique enum values:
  - `pad`, `drill`, `trace`, `via`, `region`, `zone_intent`
  - `outline`, `placement`, `courtyard`, `graphic`
- `include_geometry: boolean`

GET encoding:

- `bbox=min_x_um,min_y_um,max_x_um,max_y_um`
- `layers=F.Cu,B.Cu`
- `kinds=pad,trace,via`
- `include_geometry=true|false`

#### Spatial response

- `project_id`
- `revision`
- `query`
- `objects: SpatialObject[]`

Spatial object:

- `object_ref`
- `kind`
- `bounds`
- `layers`
- `net_id: StableId | null`
- `geometry: Geometry | null`

An object is returned when its closed bounds intersect the closed query box. Geometry is null when `include_geometry` is false.

#### Clearance query

Normalized shape:

- `probe`
  - Point: `{kind: "point", at: PointUm}`
  - Path: `{kind: "path", points: PointUm[] minimum 2, width_um: NonNegativeLengthUm}`
- `layers: PhysicalLayer[]`
- `required_clearance_um`
- `net_id: StableId | null`
- `ignore_objects: ObjectRef[]`

GET encoding:

- Exactly one of:
  - `point=x_um,y_um`
  - `path=x1_um,y1_um,x2_um,y2_um,...`
- `width_um` is required for `path`; omitted for `point`.
- Remaining parameters: `layers`, `required_clearance_um`, optional `net_id`, optional CSV `ignore_objects`.

Path probes are line-only polylines. Arc candidates use the candidate-check endpoint.

#### Clearance response

- `project_id`
- `revision`
- `legal: boolean`
- `required_clearance_um`
- `actual_clearance_um: integer | null`
- `nearest: NearestObstacle | null`
- `collisions: Collision[]`

Nearest obstacle:

- `object_ref`
- `layer`
- `probe_point`
- `obstacle_point`
- `actual_clearance_um`
- `overlap: boolean`

Rules:

- Exact geometry determines legality before response rounding.
- Reported clearance is conservatively floored to whole micrometres.
- Overlap reports `actual_clearance_um: 0` and `overlap: true`.
- Null means no obstacle exists on selected layers.
- When `net_id` is provided, same-net copper is excluded as an obstacle; board edge, holes, keep-outs, and other nets remain obstacles.

#### Candidate-check request

- `candidates`: non-empty array of `Trace | Via | ConductiveRegion`
- `ignore_objects`
- `strict_rules: boolean`

Response:

- `legal`
- `collisions`
- `diagnostics`
- `connectivity_delta`, listing joined or split component IDs without persistence.

### 2.17 OpenAPI bindings

`openapi.yaml` must use external `$ref` values into the JSON Schemas rather than restating domain objects inline.

| Endpoint | Success schema/media |
|---|---|
| `POST /projects` | `201 ProjectSnapshot`; request `CreateProjectRequest` |
| `GET /projects/{id}` | `200 ProjectSnapshot`, `ETag: "rev-{revision}"` |
| `POST /projects/{id}/ops` | `200 OperationResult` |
| `POST /projects/{id}/ops/validate` | `200 OperationResult`, `persisted:false` |
| `GET /projects/{id}/history` | `HistoryResponse` |
| `POST /part-types` | `201 PartType` |
| `GET /part-types/{id}/versions/{version}` | `PartType` |
| `POST /footprints` | `201 Footprint` |
| `GET /footprints/{id}/versions/{version}` | `Footprint` |
| `GET /projects/{id}/parts` | `PartsResponse` |
| `GET /projects/{id}/nets` | `NetsResponse` |
| `GET /projects/{id}/nets/{netId}/connectivity` | `ConnectivityResponse` |
| `GET /projects/{id}/board` | `BoardResponse` |
| `GET /projects/{id}/copper` | `CopperResponse` |
| `GET /projects/{id}/ratsnest` | `RatsnestResponse` |
| `GET /projects/{id}/checks` | `ChecksEnvelope` |
| `GET /projects/{id}/spatial` | `SpatialResponse` |
| `GET /projects/{id}/clearance` | `ClearanceResponse` |
| `POST /projects/{id}/copper/candidates/check` | `CandidateCheckResponse` |
| Render routes | Exact `image/svg+xml`, `image/png`, or `text/plain` |
| Export routes | Exact `application/zip` or `text/csv` |
| Lease routes | `LeaseRequest`, `LeaseState`, or `204` |

JSON errors:

- `404 NOT_FOUND`
- `409 REVISION_CONFLICT | OP_ID_CONFLICT | LEASE_CONFLICT`
- `422 SCHEMA_INVALID | SEMANTIC_INVALID`

Error envelope:

- `error.code`
- `error.message`
- `error.path: JSON Pointer | null`
- `error.current_revision: Revision | null`
- `error.diagnostics: Diagnostic[]`

---

## 3. Coordinate and Transform Contract

### 3.1 Unit and angle normalization

- Persisted linear values are integer micrometres.
- Persisted absolute angles are normalized to `[0, 360000)`.
- Mutation-input angles are normalized with Euclidean modulo:

```text
normalize(angle_mdeg) = ((angle_mdeg % 360000) + 360000) % 360000
```

Examples:

- `-1 → 359999`
- `360000 → 0`
- `720001 → 1`

Signed fab offsets normalize to `[-180000, 180000)`:

```text
signed_offset = normalize(raw + 180000) - 180000
```

Snapshot and immutable-asset schemas reject noncanonical angles; operation inputs accept raw angles and the reducer normalizes them.

### 3.2 Deterministic fixed-point rotation

Use a normative Q32 fixed-point rotation.

```text
Q = 2^32 = 4294967296

C(theta) = round_half_away_from_zero(cos(theta * pi / 180000) * Q)
S(theta) = round_half_away_from_zero(sin(theta * pi / 180000) * Q)
```

Cardinal coefficients are forced exactly:

| Angle | C | S |
|---|---:|---:|
| `0` | `Q` | `0` |
| `90000` | `0` | `Q` |
| `180000` | `-Q` | `0` |
| `270000` | `0` | `-Q` |

Rotate an integer vector:

```text
rx_num = x * C - y * S
ry_num = x * S + y * C

rx = round_div_half_away_from_zero(rx_num, Q)
ry = round_div_half_away_from_zero(ry_num, Q)
```

Exact signed-division rule:

```text
round_div_half_away(n, Q)
  = sign(n) * floor((abs(n) + Q / 2) / Q)
```

Requirements:

- Use `i128` intermediates.
- Do not round `x*C` and `y*S` separately.
- Round each combined coordinate once.
- Translation occurs after rotation rounding.
- Reject an output outside the coordinate domain.
- Q32 coefficient generation and coordinate division are both part of the contract; native platform `sin` output is not itself normative.

Verified reference Q32 coefficients and results:

| Angle | C | S | `(1000,0)` result | `(1000,2000)` result |
|---|---:|---:|---|---|
| `0` | `4294967296` | `0` | `(1000,0)` | `(1000,2000)` |
| `22500` | `3968032378` | `1643612827` | `(924,383)` | `(159,2230)` |
| `45000` | `3037000500` | `3037000500` | `(707,707)` | `(-707,2121)` |
| `60000` | `2147483648` | `3719550787` | `(500,866)` | `(-1232,1866)` |
| `90000` | `0` | `4294967296` | `(0,1000)` | `(-2000,1000)` |
| `180000` | `-4294967296` | `0` | `(-1000,0)` | `(-1000,-2000)` |
| `270000` | `0` | `-4294967296` | `(0,-1000)` | `(2000,-1000)` |

### 3.3 Placement transform

For a footprint coordinate `p`, first subtract the declared footprint origin:

```text
local = p - footprint.origin
```

Then:

```text
front:
  world = placement.position + rotate(placement.rotation, local.x, local.y)

back:
  mirrored = (-local.x, local.y)
  world = placement.position + rotate(placement.rotation, mirrored.x, mirrored.y)
```

Mirror always precedes placement rotation.

Nested pad-local polygon/drill coordinates are resolved in two explicit stages:

1. Apply pad-local rotation and offset using Q32 rounding into footprint coordinates.
2. Apply footprint-origin subtraction and placement transform using Q32 rounding.

This prevents implementations from silently composing and rounding transforms differently.

### 3.4 Resolved orientation

For a local oriented-primitive angle `a`:

```text
front_angle = normalize(placement_rotation + a)

back_angle  = normalize(placement_rotation + 180000 - a)
```

For a drill slot, `a` is `pad.rotation_mdeg + drill.rotation_mdeg`.

Back mirroring additionally:

- Reverses arc direction: `cw ↔ ccw`.
- Reverses polygon/ring winding.
- Toggles the resolved mirror state of text.
- Canonical output rewinds outer rings to CCW and holes to CW.

### 3.5 Side-relative layer resolution

| Selector | Front placement | Back placement |
|---|---|---|
| `*.Cu` | `F.Cu` | `B.Cu` |
| `*.Mask` | `F.Mask` | `B.Mask` |
| `*.Paste` | `F.Paste` | `B.Paste` |
| `*.SilkS` | `F.SilkS` | `B.SilkS` |
| `*.Fab` | `F.Fab` | `B.Fab` |
| `*.CrtYd` | `F.CrtYd` | `B.CrtYd` |

Rules:

- Absolute `F.*` and `B.*` layers never flip.
- `In1.Cu` and `In2.Cu` never rename.
- `Edge.Cuts` and user layers never rename.
- PTH copper span `F.Cu → B.Cu` remains physical and expands through the actual stackup.
- Absolute front/back mask entries on a PTH/NPTH pad remain on their declared physical sides.

---

## 4. Conformance Fixture Harness

### 4.1 Fixture JSON format

Each fixture is one self-contained `.fixture.json` file:

```json
{
  "$schema": "https://okpcb.dev/spec/v1/schemas/conformance-fixture.schema.json",
  "fixture_version": 1,
  "id": "transform.front.cardinals",
  "description": "Front placement at all cardinal rotations",
  "capability": "transform_geometry",
  "required_by_build_item": 1,
  "tags": ["transform", "front"],
  "input": {},
  "expect": {
    "outcome": "ok",
    "value": {},
    "diagnostic_codes": []
  }
}
```

Error expectation:

```json
{
  "outcome": "error",
  "error": {
    "stage": "schema",
    "code": "SCHEMA_INVALID",
    "path": "/board/placements/0/rotation_mdeg"
  }
}
```

#### Capability enum

- `normalize_angle`
- `transform_geometry`
- `resolve_layers`
- `resolve_footprint`
- `resolve_binding`
- `connectivity`
- `normalize_outline`
- `schema_validation`
- `export_roundtrip`

#### Input rules

Depending on capability, `input` contains one of:

- Direct transform vectors.
- Footprint plus placement and stackup.
- Part type, footprint, circuit part, and net.
- Full assets plus a minimal project snapshot.
- Authored output plus independent parsed semantic output.

No fixture inheritance, template substitution, file inclusion, or external network path is allowed. Repetition is preferable to hidden fixture construction.

#### Success comparison

- Parse actual and expected values as JSON.
- Canonicalize object-key ordering only.
- Compare integers, strings, nullability, array contents, and array order exactly.
- No geometric epsilon or snapshot wildcard.
- Extra fields fail.
- Missing fields fail.
- Output array ordering must already be canonical.
- The normal test command must never rewrite expected data.

### 4.2 Manifest

`fixtures/v1/manifest.json` contains one row per fixture:

- `id`
- relative `path`
- `capability`
- `required_by_build_item`
- `positive | rejection`
- expected semantic-output schema name

Tests fail for:

- Unlisted fixture files.
- Manifest entries without files.
- Duplicate IDs or paths.
- Capability mismatch.
- Fixtures whose expected value does not validate against its result schema.

### 4.3 Runner design

`ConformanceTarget` exposes:

- Target name.
- Supported capability set.
- `execute(fixture_id, capability, input)`.
- Deterministic JSON result or structured error.

CLI modes:

- `validate`
  - Schema-validates manifest, every fixture input, and every expected result.
- `self-test`
  - Runs controlled passing outputs and intentional mutants.
- `run --target core`
  - Executes supported production capabilities.
- `run --actual-dir <path>`
  - Compares independently produced `<fixture-id>.actual.json` files.
- `--require-capability`
  - Fails rather than skipping if the named target lacks that capability.
- `--report <path>`
  - Emits deterministic JSON report; reports are not golden inputs.

Phase 1 production execution requires only:

- `normalize_angle`
- `transform_geometry`
- `resolve_layers`

Pad, connectivity, outline, and export fixtures are authored and validated in Phase 1 but become required production runs at their corresponding build-order item. This avoids pretending that later geometry/export implementations already exist.

### 4.4 Intentional-misimplementation detection

`mutation_sentinels.rs` contains test-only targets. The unit test succeeds only when each mutant causes the harness to fail on at least one designated fixture.

Required mutants:

| Mutant | Must be killed by |
|---|---|
| Mirror local Y instead of X | Back-cardinal and origin-order fixtures |
| Rotate before mirroring | Back origin-order fixture |
| Truncate instead of half-away rounding | 22.5° and 60° fixtures |
| Normalize negative angle with signed remainder | Angle-normalization fixture |
| Flip every absolute front/back layer | Absolute-layer fixture |
| Treat `*.Cu` as every copper layer | Relative-layer fixture |
| Reverse PTH physical span on back | PTH-span fixture |
| Assume pin number equals pad number | Non-identical pin/pad fixture |
| Keep only first pad in a one-to-many mapping | One-to-many fixture |
| Treat unmapped NPTH pad as electrical | Mechanical-pad fixture |
| Treat slot as a round drill | Slot fixtures |
| Connect separated objects sharing `net_id` | Same-label-separated fixture |
| Ignore via barrel between layers | Through-via fixture |
| Treat zone intent as conductive | Zone-intent-only fixture |
| Ignore authored regions | Authored-region fixture |
| Ignore region hole rings | Region-hole fixture |
| Ignore outline cutouts | Cutout fixture |
| Comparator ignores extra actual fields | Harness self-test |
| Comparator coerces `1.0` to integer | Fractional-coordinate fixture |

Each sentinel asserts the failing fixture ID and JSON Pointer, not merely a nonzero failure count.

---

## 5. Concrete Phase 1 Fixture Catalog

### 5.1 Transform fixtures

Base placement position is `(10000, 20000)` and base local point is `(1000, 2000)` unless noted.

| Fixture | Input | Expected |
|---|---|---|
| `transform.front.cardinals` | Side F; rotations `0, 90000, 180000, 270000` | Points `(11000,22000)`, `(8000,21000)`, `(9000,18000)`, `(12000,19000)` |
| `transform.back.cardinals` | Side B; same rotations | `(9000,22000)`, `(8000,19000)`, `(11000,18000)`, `(12000,21000)` |
| `transform.front.r22500` | Local `(1000,0)`, side F, rotation `22500` | Q32 delta `(924,383)`; world `(10924,20383)` |
| `transform.nonzero-origin-order` | Origin `(100,-200)`, point `(1100,1800)`, side B, rotation `90000` | Effective local `(1000,2000)`; world `(8000,19000)` |
| `transform.angle-normalization` | `-1, 0, 359999, 360000, 720001` | `359999, 0, 359999, 0, 1` |
| `transform.round-half-away` | Rotation `60000`, points `(1,0)` and `(-1,0)` | `(1,1)` and `(-1,-1)` |
| `transform.back-orientation-and-winding` | Placement B/`90000`; local primitive angle `30000`; CCW triangle and CCW arc | Resolved angle `240000`; reflected ring rewound CCW; arc direction becomes CW |

### 5.2 Layer fixtures

| Fixture | Input | Expected |
|---|---|---|
| `layers.relative.front` | All six relative selectors on F placement | Six front-layer equivalents |
| `layers.relative.back` | Same selectors on B placement | Six back-layer equivalents |
| `layers.absolute.back-unchanged` | `F.Cu`, `B.Mask`, `In1.Cu`, `Edge.Cuts`, `User.Drawings` on B placement | Exact same names |
| `layers.pth-span.back-unchanged` | Four-layer board; PTH F-to-B span; B placement | Copper `[F.Cu, In1.Cu, In2.Cu, B.Cu]`; mask `[F.Mask,B.Mask]` |

### 5.3 Pad-kind and shape fixtures

All-shape fixtures contain five pads at world center `(10000,20000)`, zero rotation.

#### Shared shapes and expected bounds

| Shape | Input | Expected bounds |
|---|---|---|
| Circle | Diameter `1000` | `(9500,19500)–(10500,20500)` |
| Rect | `1200 × 800` | `(9400,19600)–(10600,20400)` |
| Roundrect | `1200 × 800`, radius `200` | Same bounds; radius preserved |
| Oval | `1600 × 600` | `(9200,19700)–(10800,20300)` |
| Polygon | `(-500,-400),(600,-300),(300,500),(-400,400)` | World points `(9500,19600),(10600,19700),(10300,20500),(9600,20400)` |

#### Fixtures

| Fixture | Input | Expected |
|---|---|---|
| `pads.smd.all-shapes` | Five SMD pads, `*.Cu/*.Mask/*.Paste`, no drill | All five shapes on `F.Cu/F.Mask/F.Paste`; conductive; drill null |
| `pads.pth.all-shapes` | Five PTH pads, four-layer span, round drill `400` | Each shape on all four copper layers, F/B mask, no paste; plated drill |
| `pads.npth.all-shapes` | Five NPTH pads, round drill `400`, F/B mask | No copper or paste; non-plated drill; never conductive |
| `pads.smd.back-roundrect` | Pad at local `(1000,2000)`, local angle `30000`, B placement rotation `90000` | Center `(8000,19000)`, resolved angle `240000`, `B.Cu/B.Mask/B.Paste` |
| `pads.smd.expansions` | Rect `1000×500`, mask `+50`, paste `-25` | Mask aperture `1100×600`; paste aperture `950×450` |
| `pads.smd.no-paste` | Exposed SMD pad with empty paste layers | Copper and mask emitted; paste array empty |
| `pads.pth.per-layer-shape` | Default circle `1000`; F override rect `1200×800`; B override circle `1400` | F override, default on inner layers, B override; span remains physical |

These three all-shape fixtures cover every `smd/pth/npth × circle/rect/roundrect/oval/polygon` combination.

### 5.4 Drill fixtures

| Fixture | Input | Expected |
|---|---|---|
| `drill.pth.round` | PTH, diameter `400`, center `(10000,20000)` | Plated; bounds `(9800,19800)–(10200,20200)`; four-layer span |
| `drill.pth.slot-r0` | Length `1200`, width `600`, angle `0` | Centerline ends `(9700,20000)`, `(10300,20000)`; bounds `(9400,19700)–(10600,20300)` |
| `drill.pth.slot-r90` | Same slot, angle `90000` | Ends `(10000,19700)`, `(10000,20300)`; bounds `(9700,19400)–(10300,20600)` |
| `drill.pth.slot-back` | Pad angle `30000`, drill angle `15000`, B placement `90000` | Resolved slot angle `225000`; plated; physical span unchanged |
| `drill.npth.round` | NPTH round hole `800` | Non-plated, no conductive-layer membership |
| `drill.npth.slot` | NPTH slot `1200×600` | Non-plated capsule, no connectivity |
| `drill.reject-smd-drill` | SMD with non-null drill | `SEMANTIC_INVALID` at pad drill |
| `drill.reject-pth-missing` | PTH with null drill | `SEMANTIC_INVALID` |
| `drill.reject-slot-length` | Slot length `500`, width `600` | `SEMANTIC_INVALID` |

### 5.5 Pin/pad binding fixtures

| Fixture | Input | Expected |
|---|---|---|
| `binding.non-identical-numbers` | Logical pin `"1"` maps only to footprint pad `"7"` | Resolved endpoint `part_u:pad:7`; never pad `"1"` |
| `binding.one-to-many` | Pin `"1"` maps to pads `"A"` and `"B"` | Both resolved pads carry the same logical pin/net; mapping alone does not join their geometry |
| `binding.unmapped-mechanical` | Mapped electrical pad `"1"` plus omitted NPTH pad `"MH1"` | `"MH1"` appears in mechanical pads, with no logical endpoint or net |
| `binding.reject-unresolved-net-pin` | Net uses pin `"2"` but variant provides no pad map for it | `BINDING_PIN_UNRESOLVED` |
| `binding.reject-pad-mapped-twice` | Pins `"1"` and `"2"` both map to pad `"A"` | `BINDING_PAD_AMBIGUOUS` |

### 5.6 Trace, via, region, and zone connectivity

Canonical member IDs are sorted; component IDs are assigned from the smallest member.

| Fixture | Input | Expected |
|---|---|---|
| `connectivity.trace-pad-chain` | Circle pads at `(0,0)` and `(3000,0)`, diameter `1000`; F trace width `200`, centers from `(500,0)` to `(2500,0)` | One component containing both pads and trace; complete |
| `connectivity.boundary-touch` | Same pads; trace ends at center `(2400,0)`, round cap reaches `2500` exactly | Exact tangency connects; one component |
| `connectivity.one-um-gap` | Trace ends at `(2399,0)`, cap ends at `2499`, pad begins at `2500` | Two components; incomplete |
| `connectivity.same-net-separated` | Two non-touching F traces with same `net_id` | Two components; labels do not heal gap |
| `connectivity.through-via-front-back` | F pad/trace to through via, B trace from via to B pad | One component containing two pads, two traces, and via |
| `connectivity.cross-layer-no-via` | F and B traces cross at same XY, same net, no via | Two components |
| `connectivity.same-layer-crossing` | Two same-net traces cross on F.Cu | One component |
| `connectivity.region-bridge` | Authored F.Cu rectangular region overlaps two same-net pads | One component containing region and both pads |
| `connectivity.zone-intent-only` | Same boundary represented only by zone intent | Two pad components; zone omitted from conductive members |
| `connectivity.zone-with-region` | Same zone plus matching authored region | One component; region present, zone absent from conductive members |
| `connectivity.short-different-nets` | Horizontal net-A and vertical net-B traces cross on F.Cu | One physical component with net IDs A/B; `CONNECTIVITY_SHORT`; route status fail |
| `connectivity.npth-does-not-bridge` | Two copper objects touch opposite sides of an NPTH pad/hole | Two components; NPTH absent from members |
| `connectivity.region-hole-excludes-pad` | Region outer ring covers both pads; hole ring encloses second pad | First pad joins region; second remains separate |

### 5.7 Outline fixtures

| Fixture | Input | Expected |
|---|---|---|
| `outline.rectangle` | Outer rectangle `10000×8000` | Closed valid outer; bbox `(0,0)–(10000,8000)`; area `80,000,000 um2` |
| `outline.rectangle-with-cutout` | `10000×10000` outer; `2000×2000` internal cutout | Effective area `96,000,000 um2`; one outer, one cutout |
| `outline.curved-capsule` | Lines from `(2000,0)` to `(8000,0)` and back at y=`4000`, joined by two 180° arcs centered at `(8000,2000)` and `(2000,2000)` | Closed curved contour; bbox `(0,0)–(10000,4000)` |
| `outline.winding-normalization` | CW outer and CCW cutout | Output outer CCW, cutout CW, same starting vertex when possible |
| `outline.reject-open` | Last endpoint differs from start by `1 um` | `GEOMETRY_CONTOUR_OPEN` |
| `outline.reject-self-intersection` | Bow-tie outer ring | `GEOMETRY_SELF_INTERSECTION` |
| `outline.reject-cutout-outside` | Cutout partly outside outer | `GEOMETRY_CUTOUT_OUTSIDE` |
| `outline.reject-multiple-outers` | Two outer contours | `GEOMETRY_MULTIPLE_OUTERS` |

### 5.8 Contract rejection fixtures

| Fixture | Input | Expected |
|---|---|---|
| `schema.reject-fractional-um` | `x_um: 1.5` | `SCHEMA_INVALID`, exact pointer |
| `schema.reject-unknown-field` | Valid object plus `"colour":"red"` | `SCHEMA_INVALID` |
| `schema.reject-bad-digest` | Uppercase/short digest | `SCHEMA_INVALID` |
| `schema.reject-noncanonical-angle` | Snapshot angle `360000` | `SCHEMA_INVALID`; snapshots do not normalize on read |
| `schema.reject-duplicate-id` | Two traces with same ID | `SEMANTIC_INVALID` |

### 5.9 Output-round-trip fixture contracts

These are authored and schema-validated in Phase 1; production execution becomes mandatory at build items 7–8.

| Fixture | Input | Expected semantic result |
|---|---|---|
| `roundtrip.pad-shapes` | SMD/PTH all-shape project | Parsed output contains every exact pad aperture by layer; no dependence on Gerber aperture IDs |
| `roundtrip.drills-and-slots` | PTH/NPTH round and slot project | Exact plated/non-plated inventory, diameter/length/width/rotation, and registration |
| `roundtrip.outline-cutout` | Rectangle plus cutout | One closed profile and one registered cutout |
| `roundtrip.region-connectivity` | Pads joined only by authored region | Parsed copper has one component; zone metadata alone is absent |
| `roundtrip.bom-grouping` | R1/R2 same value/package/LCSC, R3 DNP | One group, quantity 2, references `R1,R2`; R3 omitted and reported DNP |
| `roundtrip.cpl-front-back` | One F and one B placement with offsets | Parsed semantic placements exactly recover canonical part ID, side, board position, and normalized assembly rotation |

---

## 6. Phase 1 Acceptance Criteria

### 6.1 Contract acceptance

- Every schema passes its declared metaschema.
- Every `$id` is unique.
- Every `$ref` resolves through `schema-catalog.json` with network disabled.
- OpenAPI parses as 3.1.0 and has no unresolved references.
- Every JSON endpoint has explicit success and error schemas.
- Every non-JSON endpoint has its real media type.
- Domain structures are externally referenced, not duplicated inline.
- All valid examples validate.
- Every invalid example fails at the expected JSON Pointer.
- Unknown fields and fractional coordinates are rejected.
- Asset-digest vectors pass and fail as expected.
- Project snapshot remains free of history, leases, checks, or projections.

### 6.2 Transform acceptance

- Angle normalization, Q32 coefficients, front/back transforms, orientation, arc direction, ring winding, and layer resolution pass exact integer fixtures.
- Tests cover nonzero footprint origin and prove mirror-before-rotate.
- No floating-point tolerance appears in expected results.
- Repeated execution produces byte-identical canonical JSON.

### 6.3 Harness acceptance

- Manifest and fixture file sets match exactly.
- Every fixture input and expected result validates against its capability schema.
- Duplicate fixture IDs fail.
- Comparator detects missing and extra fields.
- Every required mutant is killed by a named fixture.
- Unsupported capabilities fail when explicitly required; they never silently skip.
- Phase 1 core target passes `normalize_angle`, `transform_geometry`, and `resolve_layers`.
- Later fixture categories are visibly reported as catalogued but not yet production-required.

### 6.4 Scope acceptance

- No Axum/Tokio server.
- No rusqlite or persistence.
- No renderer/exporter/parser.
- No connectivity engine masquerading as a fixture oracle.
- No KiCad dependency or generated golden-board geometry.
- No changes under `golden/`.
- No browser/TypeScript project yet.

### 6.5 Exact command chain

The worker must first install the pinned toolchain because Rust is absent on the current host:

```sh
rustup toolchain install 1.97.0 --profile minimal --component rustfmt,clippy
```

Then, from the repository root:

```sh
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

The GitHub workflow runs this chain in the same order. There must be no ignored tests, blessed-output updates, or network schema resolution.

---

## 7. Phase 1 Risks and Mitigations

| Risk | Mitigation |
|---|---|
| Contract freezes accidental ambiguity from illustrative snippets | Use consistent `PointUm` objects and explicit pad copper/mask/paste fields; record these decisions in `semantics.md` |
| API v1 vs project `schema_version: 2` confusion | State explicitly that API/spec artifact version and document-schema version are separate |
| OpenAPI 3.1 tooling interprets JSON Schema differently | Keep JSON Schema authoritative, use external refs, and test with an offline catalog |
| Rust structs drift from schemas | Validate every serialized test value against checked-in schemas; do not generate schemas from Rust |
| Schema and fixture oracle share the same bug | Hand-author expected values; never generate or bless them from production code |
| Harness appears green by skipping unsupported capabilities | Require explicit capability filters and fail when a requested capability is absent |
| Intentional mutants only prove comparator behavior | Map every semantic rule to at least one positive fixture and one mutant/rejection fixture |
| Native trigonometry changes output across platforms | Freeze Q32 coefficients and integer-division semantics; test coefficient vectors and cardinal overrides |
| Nested pad/placement transforms round in different order | Freeze two-stage resolution order and include nonzero-origin/back-placement fixtures |
| Absolute layers accidentally flip with a component | Separate relative and absolute layer types and kill the mutation explicitly |
| `*.Cu` is confused with all copper layers | Reserve it strictly for placement-side surface copper; PTH uses an explicit physical span |
| Zone intent accidentally becomes conductive | Use distinct schema types and paired zone-only/region fixtures |
| Equal net labels accidentally create connectivity | Define geometry-only connectivity and include separated same-net fixtures |
| Slots are reduced to circles or rectangles | Preserve capsule length, width, rotation, plating, and exact endpoint fixtures |
| Odd-size shapes create half-micrometre boundaries | Define bounds as conservative integer envelopes; retain exact integer center/size geometry |
| JSON values exceed future JavaScript precision | Restrict coordinates to ±1,000,000,000 um and revisions to the JSON-safe integer range |
| Asset digest is circular | Exclude only the top-level `digest` field before canonicalization; test known vectors |
| Empty project conflicts with complete-board invariants | Permit explicit empty outline/stackup/null rules only while no placement or copper exists |
| Scope expands into later geometry/kernel work | Restrict Phase 1 core to angle, transform, units, and layer resolution; catalogue later fixtures without implementing fake production behavior |
| Local machine lacks Rust | Make pinned rustup bootstrap the first documented and CI step |

---

## 8. Worker Completion Checklist

The implementation worker is done only when all of the following are true:

1. The exact Phase 1 workspace and file layout exists, with no later-phase server or persistence crate.
2. Every `spec/v1` artifact listed in this plan exists and carries the field-level contract above.
3. `semantics.md` freezes every non-schema invariant, especially transform order, Q32 rounding, layer resolution, binding, and conductive-connectivity semantics.
4. Every fixture named in this plan exists, appears once in the manifest, and has explicit input plus expected output/error data.
5. The harness validates all fixtures offline and compares actual/expected JSON exactly.
6. Every intentional mutant is detected by its designated fixture.
7. The Phase 1 production core passes angle, transform, and layer-resolution capabilities.
8. Later capabilities remain catalogued rather than silently skipped or falsely implemented.
9. The complete command chain in §6.5 succeeds without modifying checked-in expected files.
10. No files under `golden/` are changed, and no KiCad-derived data is generated.
