# OKPCB v1 Specification

This directory freezes the OKPCB v1 contract artifacts.

## Normative hierarchy

1. `DESIGN.md` (repo root) — product intent and architecture.
2. `openapi.yaml` — HTTP paths, parameters, status codes, headers, media types.
3. `schemas/*.schema.json` — JSON payload structure (dialect 2020-12).
4. `semantics.md` — invariants JSON Schema cannot express.
5. `examples/` and `fixtures/v1` — executable examples of those rules.

A conflict is fixed in the same change across all affected artifacts; an
implementation must not silently pick one source of truth.

## Files

- `openapi.yaml` — OpenAPI **3.1.0**, external `$ref` into the JSON Schemas.
- `schema-catalog.json` — maps every canonical `$id` to a repository-relative
  path; used by `okpcb-contracts` for offline resolution.
- `schemas/` — the 25 versioned JSON Schemas (see below).
- `semantics.md` — normative invariants (transforms, Q32 rounding, layers,
  bindings, connectivity, digest).
- `examples/valid/` — documents that validate.
- `examples/invalid/` — documents that fail at an expected JSON Pointer
  (plus one semantic-invalid case caught by fixtures).

## Schema catalog

| Schema | Contents |
|---|---|
| `common.schema.json` | Scalars, `PointUm`, `SizeUm`, `BoundsUm`, `AssetRef`, `PinRef`, `ObjectRef` |
| `layers.schema.json` | Physical/surface/user layers, side-relative selectors, stackup |
| `geometry.schema.json` | Lines, arcs, rings, polygons, pad shapes, graphics, outlines |
| `assets.schema.json` | Immutable asset envelope |
| `footprint.schema.json` | Footprint, pad, drill, mask/paste, graphics, courtyard |
| `package-binding.schema.json` | Package variant and explicit pin-to-pad map |
| `part-type.schema.json` | Immutable logical part type, pins, symbol units, variants |
| `circuit.schema.json` | Part instances, nets, no-connects, net classes |
| `rules.schema.json` | Global copper/via/drill/mask/silk/placement rules |
| `copper.schema.json` | Trace, via, zone-intent, conductive-region shapes |
| `board.schema.json` | Outline, stackup, placement, copper, nullable rules |
| `fab.schema.json` | Per-part assembly state and export profile |
| `project-snapshot.schema.json` | Complete materialized project document |
| `operations.schema.json` | Discriminated union of every v1 domain operation |
| `operation-envelope.schema.json` | Atomic/idempotent operation-batch request |
| `operation-result.schema.json` | Commit/dry-run result and diagnostic delta |
| `checks-envelope.schema.json` | Diagnostic, ERC, placement, DRC, route, fab |
| `connectivity.schema.json` | Per-net components and unresolved endpoints |
| `ratsnest.schema.json` | Derived deterministic airwire response |
| `spatial.schema.json` | Spatial query and response object records |
| `clearance.schema.json` | Point/polyline probe and nearest-obstacle response |
| `candidate-check.schema.json` | Proposed-copper request and check response |
| `read-models.schema.json` | `/parts`, `/nets`, `/board`, `/copper` wrappers |
| `api-lifecycle.schema.json` | Creation, history, lease, structured errors |
| `conformance-fixture.schema.json` | Fixture envelope and capability inputs/outputs |

Conformance fixtures live in `../../fixtures/v1` and are driven by
`okpcb-conformance`.
