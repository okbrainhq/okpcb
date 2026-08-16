# OKPCB v1 — Semantics

This document is normative for invariants that JSON Schema cannot express.
Where this document and the JSON Schemas disagree, this document wins for
invariants; the Schemas win for payload structure. `openapi.yaml` wins for HTTP
paths, parameters, status codes, headers, and media types. `DESIGN.md` remains
product intent.

## 1. Versions

- OpenAPI: **3.1.0**. JSON Schema dialect: **2020-12**. API base: `/api/v1`.
- Schema URI base: `https://okpcb.dev/spec/v1/schemas/`.
- Project `schema_version` is the integer **2**. It is a *document* schema
  version, independent of the API/spec artifact version.
- Asset `version` is an independent positive integer per `(id, version)`.
- Fixture `fixture_version` is the integer **1**.
- Breaking payload changes require `spec/v2`; v1 schemas are never weakened.

## 2. Coordinate system and numeric contract

- Distances are integer micrometres (`um`); angles are integer millidegrees
  (`mdeg`). No floating-point values appear in persisted or canonical output.
- Board +X is right and +Y is up when viewed from the front. Positive rotation
  is counter-clockwise in the front view.
- Persisted absolute angles are normalized to `[0, 360000)`.
- Mutation-input angles are normalized with Euclidean modulo:
  `normalize(a) = ((a % 360000) + 360000) % 360000`.
- Signed fab offsets normalize to `[-180000, 180000)`:
  `offset = normalize(raw + 180000) - 180000`.
- API input coordinates must be lexical JSON integer tokens. `1.0`, `1e3`,
  `NaN`, and numeric strings are rejected.

## 3. Deterministic fixed-point (Q32) rotation

- `Q = 2^32 = 4294967296`.
- Coefficients: `C(θ) = round_half_away(cos(θ·π/180000)·Q)` and
  `S(θ) = round_half_away(sin(θ·π/180000)·Q)`, with cardinals forced exactly:

  | Angle | C | S |
  |---|---:|---:|
  | 0 | Q | 0 |
  | 90000 | 0 | Q |
  | 180000 | -Q | 0 |
  | 270000 | 0 | -Q |

- Rotate an integer vector `(x, y)`:
  - `rx_num = x·C − y·S`
  - `ry_num = x·S + y·C`
  - `rx = round_div_half_away(rx_num, Q)`
  - `ry = round_div_half_away(ry_num, Q)`
- `round_div_half_away(n, Q) = sign(n) · floor((|n| + Q/2) / Q)`.
- Requirements: `i128` intermediates; do **not** round `x·C` and `y·S`
  separately (round each combined coordinate once); translation occurs *after*
  rotation rounding; reject outputs outside the coordinate domain.
- Verified coefficient and result vectors live in
  `crates/core/tests/transform_contract.rs`.

## 4. Placement transforms

For footprint-local point `p`, first subtract the footprint origin:
`local = p − footprint.origin`. Then:

- **front:** `world = position + rotate(rotation, local.x, local.y)`
- **back:**  `world = position + rotate(rotation, −local.x, local.y)`

Mirroring always precedes placement rotation. Nested pad-local polygon/drill
coordinates resolve in two explicit stages (Q32 rounding at each stage):

1. pad-local rotation + offset → footprint coordinates;
2. footprint-origin subtraction + placement transform → board coordinates.

### Resolved orientation

For a local oriented-primitive angle `a`:

- `front_angle = normalize(placement_rotation + a)`
- `back_angle  = normalize(placement_rotation + 180000 − a)`

For a drill slot, `a = pad.rotation_mdeg + drill.rotation_mdeg`.

Back mirroring additionally: reverses arc direction (`cw ↔ ccw`), reverses
polygon/ring winding, toggles text mirror state. Canonical output rewinds outer
rings to CCW and holes to CW.

## 5. Layer resolution

| Selector | Front | Back |
|---|---|---|
| `*.Cu` | `F.Cu` | `B.Cu` |
| `*.Mask` | `F.Mask` | `B.Mask` |
| `*.Paste` | `F.Paste` | `B.Paste` |
| `*.SilkS` | `F.SilkS` | `B.SilkS` |
| `*.Fab` | `F.Fab` | `B.Fab` |
| `*.CrtYd` | `F.CrtYd` | `B.CrtYd` |

- Absolute `F.*`/`B.*` layers never flip; `In1.Cu`/`In2.Cu` never rename;
  `Edge.Cuts` and user layers never rename.
- A PTH copper span `F.Cu → B.Cu` is physical and expands through the actual
  stackup sequence (2–4 copper layers, no gaps, `F.Cu` first, `B.Cu` last). A
  back placement never reverses a through span.
- Relative selectors are legal only inside footprint assets. Project copper
  (traces, vias, regions, zone intents) always uses absolute physical layers.

## 6. Immutable assets and digest

- An asset is identified by `(id, version)`; `digest` verifies exact content.
- Digest = lowercase `sha256:` + SHA-256 over RFC 8785 canonical JSON of the
  complete asset with the top-level `digest` property omitted.
- Reusing `(id, version)` with different canonical content is a conflict.
- Schemas validate digest *syntax*; `okpcb-contracts` validates digest *value*.

## 7. Rings, polygons, and bounds

- A ring has ≥3 distinct points; the closing point is implicit (repeating the
  first point is invalid). Rings are simple (no self-intersection/touch).
- Canonical winding: outer ring CCW, hole rings CW.
- A polygon is `{rings: [outer, hole…]}`. Holes are strictly inside the outer
  ring and may not overlap or touch one another.
- Bounds are the smallest integer envelope: lower exact fractional limits are
  floored, upper exact fractional limits are ceiled.

## 8. Referential invariants (circuit, parts, binding)

- Part IDs and references are unique (references are case-sensitive).
- Every referenced part type and package variant must resolve.
- A pin belongs to at most one net, and never to both a net and `no_connects`.
- Net IDs and names are unique; every net's class resolves.
- Via diameter must exceed via drill; required trace width is the greater of
  the global minimum and the class width; inter-net clearance is the maximum of
  the global minimum and both classes' clearances.
- Package binding: each mapped pin exists in the parent part type; each mapped
  pad exists in the pinned footprint; a pin maps at most once; a pad maps to at
  most one logical pin. Pin/pad number equality is never assumed. Pads omitted
  from the map are mechanical/thermal/non-logical. Any pin used by a net must
  resolve to at least one conductive pad.

## 9. Conductive connectivity

- Same-layer conductive overlap (closed-set, including exact boundary tangency)
  connects pads, traces, via annuli, and regions.
- A via barrel connects its layer annuli; crossing copper on different layers
  does not connect without a via/PTH barrel.
- Matching `net_id` values do not connect separated geometry. Different net IDs
  touching/overlapping produce a short.
- Zone intent is metadata and never conductive. NPTH pads/drills never create
  electrical connectivity.

## 10. Determinism

- Reducer output, canonical JSON, sorted ID-keyed arrays, and layer ordering
  are deterministic. Geometric order is preserved for stackup layers, path
  segments, contour segments, and ring vertices. ID-keyed arrays are sorted
  lexicographically by ID in kernel output.

## 11. Conformance harness

- Fixtures are self-contained (no inheritance, templates, includes, or network).
- Comparison canonicalizes object-key ordering only; integers, strings, nulls,
  arrays, and array order compare exactly. Extra/missing fields and fractional
  coordinates fail.
- Phase 1 production capabilities: `normalize_angle`, `transform_geometry`,
  `resolve_layers`. Other capabilities are catalogued and validated but not
  production-run until their build item.
