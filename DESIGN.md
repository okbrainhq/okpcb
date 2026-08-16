# DESIGN.md — PCB Design Tool for the AI-Agent Era

> **Status:** Agreed spec. This document is the single source of truth for the product.
> **Audience:** human contributors, AI agents, and implementers of the agent-first PCB workflow.
> **First golden integration board:** Bread Modular **IMIX v2.0.0** (`golden/bread-modular/modules/imix`). IMIX is the first system test, not the boundary of the product.

---

## 1. Thesis

We are building a **web-hosted PCB design tool** for modular-synth electronics and progressively more demanding boards: Eurorack-scale designs, 2–4 copper layers, SMD/THT parts, and MCUs such as RP2350 and ESP32. Both **AI agents** and **humans** interact with it, and agents primarily work **without vision**.

The core inversion that defines everything else:

> **The board is a DOCUMENT, not a canvas.**

A deterministic “dumb kernel” holds a typed board document, an HTTP mutation API, geometry and electrical validators, spatial queries, projections, and manufacturing exporters. There are **no AI models inside**, no chat, and no MCP. Humans and agents use the same public API.

> **If the UI can persist it and `curl` cannot, the design is wrong.**

Every persistent action available in the browser must be expressible as an HTTP operation. Every important property a human sees must be available as structured data. Selection highlights, hover state, viewport position, and drag previews may remain ephemeral client state because they do not change the board.

---

## 2. Two Views of One Board — Wiring and Routing

Like KiCad, one board is understood through **two complementary views**. They are projections of one part-and-net model, not separate sources of truth.

### 2.1 Wiring view (schematic)

- Shows how component pins are electrically connected: the logical graph.
- A part has a reference designator such as `U1` or `R4` and pins with stable numbers, names, and electrical types.
- A multi-unit symbol may expose several visual units while still representing one physical part.
- A connection is a **net**: a named set of `{part_id, pin_number}` endpoints.
- Explicit no-connect declarations distinguish intentional open pins from mistakes.
- It knows nothing about placement, copper layers, or physical pad locations.
- Projection: `GET /projects/:id/render/wiring.svg`.

### 2.2 Routing view (board and copper)

- Shows where parts physically sit and how their pads are joined by copper.
- A footprint contains SMD, plated-through-hole (PTH), and non-plated-through-hole (NPTH) geometry, plus mask, paste, silk, fab, and courtyard primitives.
- A placement resolves the footprint into board coordinates using `(x, y, rotation, side)`.
- Copper consists of traces, vias, and explicitly authored conductive regions. Optional zone intent describes desired plane behavior but is not itself conductive.
- Multiple copper layers are supported, including `F.Cu`, inner layers, and `B.Cu`.
- Projections: board SVG/PNG and occupancy/debug views.

### 2.3 The link — one part, two faces

| | Wiring view | Routing view |
|---|---|---|
| Component definition | Immutable part type: pins and symbol units | Immutable footprint: pads, drills, and graphics |
| Part instance `U1` | `circuit.parts[U1]` | `board.placements[U1]` |
| Connection `IN_1` | Net with part-pin endpoints | Traces, vias, pads, and regions belonging to the net |
| Endpoint | Pin | One or more mapped pads |
| Stored in | `circuit` | `board` |

A versioned package binding explicitly maps logical pin numbers to footprint pad numbers. The mapping supports one pin to multiple pads, and permits mechanical or thermal pads that map to no logical pin. It never assumes that pin number and pad number are identical.

The workflow is:

1. Author immutable part types, footprints, and package bindings.
2. Author the logical circuit: part instances, nets, net classes, and no-connects.
3. Place the parts.
4. Author traces, vias, zone intents, and final conductive regions.
5. Use connectivity, spatial, DRC, and fabrication checks until the board is complete.

---

## 3. Non-Negotiable Decisions

1. **One project document, layered by meaning.**
   - `circuit` — part instances, nets, net classes, and no-connects.
   - `board` — coordinate contract, outline, stackup, placements, and copper.
   - `fab` — assembly metadata such as LCSC part number, DNP state, and rotation offset.

   Operation history and active edit leases are persistence concerns, not board-domain fields.

2. **Library assets are immutable files, not menu choices.** Part types and footprints are versioned or content-addressed JSON assets. Creating a changed asset creates a new version; it cannot silently alter an existing project. Shipped assets are examples, not an allowed set. The kernel validates their structure and geometry but never invents them.

3. **Views are projections, never stored.** Wiring SVG, board SVG/PNG, occupancy views, connectivity, and check overlays are derived from the materialized project snapshot. Persistent browser edits use the same operations as agents.

4. **Checks and spatial queries are the eyes.** Structured ERC, DRC, routing, fabrication, connectivity, clearance, and bounding-box queries replace vision. The kernel measures and validates; it does not make routing decisions.

5. **No KiCad dependency and no KiCad import path.** Golden KiCad projects may be manually inspected as reference material. The product and milestone tooling do not parse, import, convert, replay, or mechanically extract their placements, tracks, vias, zones, or filled polygons. The product never invokes KiCad at runtime and does not emit `.kicad_pcb`.

6. **Fabrication output is validated semantically.** The required fabrication outputs are Gerber/Excellon, BOM CSV, and CPL CSV. Generated files are parsed back by an independent test path and checked for manufacturing structure, geometry, electrical connectivity, and consistency with the authored project. Golden files are comparison references, not byte-for-byte or point-for-point targets.

7. **IMIX is the first integration board, not the only test.** Small synthetic conformance fixtures test geometry primitives and transforms. IMIX proves the first full workflow. Later golden boards expand the same product without IMIX-specific behavior.

8. **Build the API and deterministic kernel before the editor.** The browser client is a client of proven capabilities, not a second implementation of them.

9. **Never write:** an in-kernel brain, an autorouter, an automatic copper-pour/fill engine, or a datasheet parser. Explicit final copper regions are supported and may be authored manually.

---

## 4. Architecture

### 4.1 System overview

```text
                 ┌───────────────────────────────────────────┐
                 │              BROWSER CLIENT               │
                 │   human editor; ephemeral viewport state  │
                 │   all persistent edits use public ops     │
                 └─────────────────────┬─────────────────────┘
                                       │ HTTP
                 ┌─────────────────────┴─────────────────────┐
                 │              AGENT / CURL CLIENT          │
                 │   reads structured state and authors ops  │
                 └─────────────────────┬─────────────────────┘
                                       │ JSON operations/queries
                                       ▼
┌────────────────────────────────────────────────────────────────────────┐
│                         DUMB KERNEL                                    │
│                                                                        │
│  deterministic reducer      validators + spatial index                 │
│  materialized snapshot      projections (SVG/PNG/text)                 │
│  immutable asset store      exporters (Gerber/drill/BOM/CPL)           │
│                                                                        │
│  separate append-only operation log + snapshots + project revision    │
│  transient project lease state                                         │
└────────────────────────────────────────────────────────────────────────┘
```

Routing is not a separate service. An agent or human authors copper through ordinary operations. The kernel stores the result, exposes exact measurements, and validates it.

Golden repositories and production archives sit outside this architecture. They may be viewed by humans or agents while learning a board’s intent, but are not consumed by a runtime importer, extractor, or replay pipeline.

### 4.2 Seams

External concerns live behind explicit interfaces.

| Adapter | Seam | Direction | Notes |
|---|---|---|---|
| Browser renderer | Project render/query endpoints | out | Projections only; never authoritative |
| Persistence | Operation log + snapshot repository | in/out | Reducer remains deterministic |
| Gerber/drill exporter | `GET /projects/:id/export/gerber.zip` | out | RS-274X/X2 + Excellon |
| BOM exporter | `GET /projects/:id/export/bom.csv` | out | JLCPCB-compatible columns |
| CPL exporter | `GET /projects/:id/export/cpl.csv` | out | Vendor transform is an export profile |
| Semantic fab checker | Generated files → parsed geometry/report | test | Independent from exporter implementation |
| External fab viewer | Manual upload | external | Release sanity check, not a product dependency |

There is deliberately no autorouting seam and no KiCad seam.

### 4.3 What the kernel is not

- No chat or conversational agent
- No MCP server
- No ML model
- No autorouter
- No automatic zone-fill/pour engine
- No datasheet parser
- No allowed-parts enforcement
- No KiCad importer, converter, invocation, interchange, or oracle
- No IMIX-specific code paths

### 4.4 Manual routing — the client is the router

The routing loop is:

1. **Read exact state.** Query nets, placements, current copper, disconnected net components, ratsnest, nearby obstacles, and clearances.
2. **Probe a candidate.** Submit proposed trace/via/region geometry to the read-only candidate checker.
3. **Author an operation.** Add or modify traces, vias, zone intents, or conductive regions through `POST /projects/:id/ops`.
4. **Validate.** Read structured DRC and connectivity diagnostics with object IDs and coordinates.
5. **Repeat** until every required net is one connected component and no non-allow-listed violations remain.

The contract is **“geometry in, measurements and validation out.”** Net classes supply minimum width, clearance, via limits, and optional layer preferences. These are constraints, not routing decisions.

A geometrically valid operation that creates a DRC violation is accepted by default and reported as a diagnostic, so a client can make intermediate edits. A client may request `strict_drc: true` to reject such a batch atomically.

### 4.5 Manual planes without a pour engine

The document separates:

- **Zone intent:** net, layer, boundary, clearance, thermal policy, and priority.
- **Conductive regions:** the explicit final polygons that actually become copper.

The kernel does not derive a filled region from zone intent. A human or agent authors final polygon rings through the same API as other copper. The kernel validates those polygons, includes them in connectivity, and exports them. A plane-connected net counts as routed only when the authored conductive regions physically connect its required pads; zone intent alone never closes an airwire.

---

## 5. Document Schema

The snippets below illustrate the contract; the normative implementation schemas must be published as versioned JSON Schema/OpenAPI artifacts.

### 5.1 Project snapshot

```json
{
  "id": "proj_8f3a2c",
  "schema_version": 2,
  "revision": 42,
  "name": "IMIX independent rebuild",
  "coordinate_system": {
    "linear_unit": "um",
    "angle_unit": "mdeg",
    "x_axis": "right",
    "y_axis": "up",
    "positive_rotation": "counter_clockwise_front_view",
    "bottom_transform": "mirror_local_x_then_rotate"
  },
  "circuit": {
    "parts": [
      {
        "id": "part_u1",
        "reference": "U1",
        "value": "MCP6002-xSN",
        "part_type": {
          "id": "pt_mcp6002",
          "version": 1,
          "digest": "sha256:..."
        },
        "package_variant_id": "soic8_ep"
      }
    ],
    "nets": [
      {
        "id": "net_in_1",
        "name": "IN_1",
        "net_class_id": "audio",
        "pins": [
          { "part_id": "part_input1", "pin_number": "1" },
          { "part_id": "part_r4", "pin_number": "2" }
        ]
      }
    ],
    "no_connects": [
      { "part_id": "part_input1", "pin_number": "5" }
    ],
    "net_classes": [
      {
        "id": "audio",
        "track_width_um": 200,
        "clearance_um": 200,
        "via_diameter_um": 600,
        "via_drill_um": 300,
        "layer_preference": ["F.Cu", "B.Cu"]
      }
    ]
  },
  "board": {
    "outline": {
      "contours": [
        {
          "kind": "outer",
          "segments": [
            { "kind": "line", "from": [0, 0], "to": [30480, 0] },
            { "kind": "line", "from": [30480, 0], "to": [30480, 68580] },
            { "kind": "line", "from": [30480, 68580], "to": [0, 68580] },
            { "kind": "line", "from": [0, 68580], "to": [0, 0] }
          ]
        }
      ]
    },
    "stackup": {
      "board_thickness_um": 1600,
      "layers": [
        { "name": "F.Cu", "kind": "copper", "thickness_um": 35 },
        { "name": "In1.Cu", "kind": "copper", "thickness_um": 35 },
        { "name": "In2.Cu", "kind": "copper", "thickness_um": 35 },
        { "name": "B.Cu", "kind": "copper", "thickness_um": 35 }
      ]
    },
    "placements": [
      {
        "part_id": "part_u1",
        "position": { "x_um": 20000, "y_um": 30000 },
        "rotation_mdeg": 0,
        "side": "F"
      }
    ],
    "copper": {
      "traces": [],
      "vias": [],
      "zone_intents": [],
      "regions": []
    }
  },
  "fab": {
    "parts": [
      {
        "part_id": "part_u1",
        "lcsc_part": null,
        "dnp": false,
        "rotation_offset_mdeg": 0
      }
    ],
    "profile": "jlcpcb"
  }
}
```

`revision` identifies the materialized snapshot returned by the repository. The append-only operations that produced it and active leases are retrieved separately; they are not embedded into the board domain document.

### 5.2 Coordinate and transform contract

Canonical persisted geometry uses integers:

- Distance: micrometres (`um`).
- Angle: millidegrees (`mdeg`), normalized to `0 <= angle < 360000`.
- Board X increases right and Y increases up when viewed from the front.
- Positive rotation is counter-clockwise in that front view.
- Footprint-local geometry is authored in a front-side view around a declared local origin.

Placement transforms are exactly:

```text
front: world = translation + rotate(rotation, local_x, local_y)
back:  world = translation + rotate(rotation, -local_x, local_y)
```

For a back placement, side-relative `*.Cu`, `*.Mask`, `*.Paste`, `*.SilkS`, and `*.Fab` layers resolve to their back equivalents. Through-hole pad stacks retain their declared physical layer spans. Inner layers are not renamed by a footprint flip.

Vendor formats do not change canonical coordinates. Each export profile explicitly defines its manufacturing origin, Y-axis convention, bottom-side rotation convention, numeric rounding, and rotation offset application. CPL coordinates are therefore a deterministic projection, never persisted board coordinates.

### 5.3 Immutable part type and package binding

```json
{
  "id": "pt_mcp6002",
  "version": 1,
  "digest": "sha256:...",
  "name": "MCP6002 dual op-amp",
  "manufacturer": "Microchip",
  "pins": [
    { "number": "1", "name": "OUTA", "type": "output" },
    { "number": "2", "name": "INA-", "type": "input" },
    { "number": "3", "name": "INA+", "type": "input" },
    { "number": "4", "name": "V-", "type": "power_in" },
    { "number": "5", "name": "INB+", "type": "input" },
    { "number": "6", "name": "INB-", "type": "input" },
    { "number": "7", "name": "OUTB", "type": "output" },
    { "number": "8", "name": "V+", "type": "power_in" }
  ],
  "symbol_units": [
    { "id": "A", "pin_numbers": ["1", "2", "3"] },
    { "id": "B", "pin_numbers": ["5", "6", "7"] },
    { "id": "POWER", "pin_numbers": ["4", "8"] }
  ],
  "package_variants": [
    {
      "id": "soic8_ep",
      "footprint": {
        "id": "fp_soic8_ep",
        "version": 1,
        "digest": "sha256:..."
      },
      "pin_pad_map": [
        { "pin_number": "1", "pad_numbers": ["1"] },
        { "pin_number": "2", "pad_numbers": ["2"] }
      ]
    }
  ]
}
```

The project does not duplicate pin definitions. Nets refer to stable part/pin endpoints, and the selected package binding resolves them to pads. A mapping may contain multiple pads for one pin. Footprint pads omitted from the mapping are mechanical, thermal, or otherwise non-logical. Every electrical pin used by a net must resolve to at least one conductive pad.

Assets are immutable. A project pins an exact `{id, version, digest}`. Updating a library asset creates a new version and requires an explicit project migration operation.

### 5.4 Footprint geometry

```json
{
  "id": "fp_soic8_ep",
  "version": 1,
  "digest": "sha256:...",
  "name": "SOIC-8-1EP",
  "origin": { "x_um": 0, "y_um": 0 },
  "pads": [
    {
      "number": "1",
      "kind": "smd",
      "at": { "x_um": -2475, "y_um": 1905 },
      "rotation_mdeg": 0,
      "shape": {
        "kind": "roundrect",
        "size": { "w_um": 1950, "h_um": 600 },
        "radius_um": 150
      },
      "layers": ["*.Cu", "*.Mask", "*.Paste"],
      "drill": null,
      "mask_expansion_um": 0,
      "paste_expansion_um": 0
    },
    {
      "number": "9",
      "kind": "smd",
      "at": { "x_um": 0, "y_um": 0 },
      "rotation_mdeg": 0,
      "shape": {
        "kind": "rect",
        "size": { "w_um": 2290, "h_um": 3000 }
      },
      "layers": ["*.Cu", "*.Mask"],
      "drill": null,
      "zone_connect": "solid"
    }
  ],
  "graphics": [
    {
      "kind": "line",
      "layer": "*.SilkS",
      "from": [-3000, -3000],
      "to": [3000, -3000],
      "width_um": 150
    }
  ],
  "courtyard": {
    "rings": [[[-4500, -3300], [4500, -3300], [4500, 3300], [-4500, 3300]]]
  }
}
```

Required geometry support:

- Pad kinds: `smd`, `pth`, `npth`.
- Pad shapes: circle, rectangle, round-rectangle, oval, and polygon.
- Drills owned by pads: round or slot, with size and rotation.
- Per-layer pad stacks and copper shapes where required.
- Side-relative and absolute layers.
- Mask and paste expansion/override.
- Zone connection and thermal overrides.
- Graphics: lines, arcs, polygons, rectangles, circles, and text on silk/fab/courtyard/user layers.
- Board outer contours and cutouts made from closed line/arc paths.

A PTH/NPTH drill is part of its pad definition; it is not an unrelated hole array. Standalone mechanical holes are represented as NPTH pads with no logical pin mapping.

### 5.5 Copper

```json
{
  "traces": [
    {
      "id": "trace_001",
      "net_id": "net_in_1",
      "layer": "F.Cu",
      "width_um": 200,
      "start": [20000, 30000],
      "path": [
        { "kind": "line", "to": [25000, 30000] },
        { "kind": "line", "to": [25000, 35000] }
      ]
    }
  ],
  "vias": [
    {
      "id": "via_001",
      "net_id": "net_in_1",
      "position": [25000, 35000],
      "diameter_um": 600,
      "drill_um": 300,
      "span": ["F.Cu", "B.Cu"]
    }
  ],
  "zone_intents": [
    {
      "id": "zone_gnd_in1",
      "net_id": "net_gnd",
      "layer": "In1.Cu",
      "boundary": [[[500, 500], [29980, 500], [29980, 68080], [500, 68080]]],
      "clearance_um": 200,
      "thermal": { "spoke_count": 4, "spoke_width_um": 250 }
    }
  ],
  "regions": [
    {
      "id": "region_gnd_in1_1",
      "zone_intent_id": "zone_gnd_in1",
      "net_id": "net_gnd",
      "layer": "In1.Cu",
      "rings": [
        [[500, 500], [12000, 500], [12000, 12000], [500, 12000]]
      ]
    }
  ]
}
```

Trace paths support line and arc primitives. V1 requires through vias; the span field leaves a compatible path for blind/buried support later. Regions support an outer ring and hole rings and are final conductive geometry. Connectivity is computed from actual overlaps among resolved pads, traces, via annuli/spans, and regions—not from matching net labels alone.

### 5.6 Checks envelope

```json
{
  "project_id": "proj_8f3a2c",
  "revision": 42,
  "erc": {
    "status": "pass",
    "errors": [],
    "warnings": []
  },
  "drc": {
    "status": "fail",
    "errors": [
      {
        "code": "DRC_CLEARANCE",
        "objects": ["trace_001", "part_r1:pad:2"],
        "location": { "x_um": 24120, "y_um": 30000, "layer": "F.Cu" },
        "actual_um": 180,
        "required_um": 200
      }
    ]
  },
  "route": {
    "status": "incomplete",
    "unrouted_nets": ["net_in_2"],
    "disconnected_components": { "net_in_2": 2 },
    "airwires": 1,
    "via_count": 12,
    "total_trace_um": 402100
  },
  "fab": {
    "status": "warn",
    "missing_lcsc": ["C2"],
    "dnp_parts": ["R9"]
  }
}
```

Every diagnostic has a stable code, involved object IDs, and coordinates where applicable. Clients must not parse human prose to act on checks.

### 5.7 Persistence boundaries

The persistence layer stores:

- An append-only, idempotent operation log.
- Periodic materialized snapshots and their revisions.
- Immutable library assets.
- Transient project-level edit leases.

The board snapshot does not contain its operation history or active lease state. Snapshot compaction may change storage layout but must not change reducer results or operation semantics.

---

## 6. API Surface

### 6.1 Conventions

- Base URL: `http://localhost:<port>/api/v1`; v1 is local-only.
- Resource bodies and structured errors use JSON.
- SVG, PNG, text, CSV, and ZIP responses use their real media types rather than JSON wrappers.
- All project reads and writes are scoped under `/projects/:id`.
- Every persistent board-domain mutation goes through one operation-batch endpoint and the same deterministic reducer. Project creation, immutable asset creation, and transient lease management are separate lifecycle operations.
- `GET /projects/:id` returns a revision and `ETag`.
- No authentication in v1. `author` values are audit labels, not verified identities.
- `404` means unknown ID; `409` means stale revision, lease conflict, or idempotency conflict; `422` means structurally invalid input. DRC diagnostics do not normally produce `422`.

### 6.2 Endpoints

| Method | Path | Purpose / media type |
|---|---|---|
| `POST` | `/projects` | Create an empty project |
| `GET` | `/projects/:id` | Read materialized project snapshot + revision |
| `POST` | `/projects/:id/ops` | Apply one atomic operation batch |
| `POST` | `/projects/:id/ops/validate` | Dry-run the same batch without persistence |
| `GET` | `/projects/:id/history` | Read operation envelopes; not embedded in snapshot |
| `POST` | `/part-types` | Create immutable part-type version |
| `GET` | `/part-types/:id/versions/:version` | Read exact part-type version |
| `POST` | `/footprints` | Create immutable footprint version |
| `GET` | `/footprints/:id/versions/:version` | Read exact footprint version |
| `GET` | `/projects/:id/parts` | Parts, resolved assets, placements, and fab state |
| `GET` | `/projects/:id/nets` | Nets, classes, endpoints, and summary connectivity |
| `GET` | `/projects/:id/nets/:netId/connectivity` | Connected components and exact remaining endpoints |
| `GET` | `/projects/:id/board` | Outline, stackup, placements, and rule configuration |
| `GET` | `/projects/:id/copper` | Traces, vias, zone intents, and regions |
| `GET` | `/projects/:id/ratsnest` | Airwires derived from disconnected components |
| `GET` | `/projects/:id/checks` | ERC/DRC/route/fab envelopes |
| `GET` | `/projects/:id/spatial?bbox=...&layers=...` | Exact objects and bounds in a region |
| `GET` | `/projects/:id/clearance?...` | Nearest obstacle and legal clearance at a point/path |
| `POST` | `/projects/:id/copper/candidates/check` | Dry-run proposed copper geometry and return collisions |
| `GET` | `/projects/:id/render/wiring.svg` | `image/svg+xml` |
| `GET` | `/projects/:id/render/board.svg` | `image/svg+xml` |
| `GET` | `/projects/:id/render/board.png` | `image/png` |
| `GET` | `/projects/:id/render/occupancy.txt` | `text/plain`; debugging aid, not the precise router API |
| `GET` | `/projects/:id/export/gerber.zip` | `application/zip`; Gerber + Excellon |
| `GET` | `/projects/:id/export/bom.csv` | `text/csv` |
| `GET` | `/projects/:id/export/cpl.csv` | `text/csv` |
| `POST` | `/projects/:id/lease` | Acquire or renew an optional project-level lease |
| `DELETE` | `/projects/:id/lease` | Release the caller-labelled project lease |
| `GET` | `/projects/:id/lease` | Read active lease state |

### 6.3 Operation envelope and mutation semantics

```json
{
  "op_id": "op_01J5...",
  "author": "agent:board-layout-v3",
  "expected_revision": 41,
  "strict_drc": false,
  "operations": [
    {
      "type": "place_part",
      "part_id": "part_u1",
      "position": { "x_um": 20000, "y_um": 30000 },
      "rotation_mdeg": 0,
      "side": "F"
    },
    {
      "type": "add_trace",
      "trace": {
        "id": "trace_001",
        "net_id": "net_in_1",
        "layer": "F.Cu",
        "width_um": 200,
        "start": [20000, 30000],
        "path": [{ "kind": "line", "to": [25000, 30000] }]
      }
    }
  ]
}
```

Rules:

- A batch is atomic: all operations apply or none do.
- `op_id` is idempotent. Retrying the identical envelope returns the original result. Reusing it with different content returns `409`.
- `expected_revision` provides optimistic concurrency. A stale revision returns `409` with the current revision.
- Schema errors, missing references, invalid transforms, self-intersecting invalid geometry, and lease conflicts reject the batch.
- A valid edit that creates an open net or DRC violation normally commits and updates diagnostics. `strict_drc: true` makes new DRC errors reject the batch.
- The response returns the new revision, operation result IDs, and diagnostic deltas.
- Undo is a new compensating operation; logged history is never rewritten.
- V1 leases cover the whole project. Spatial/region leases are deferred until real concurrent-edit evidence justifies their complexity.

Core operation types include asset migration, add/remove part, set net/no-connect/net class, set outline/stackup/rules, place/move/rotate/flip part, and add/update/remove trace, via, zone intent, or conductive region.

---

## 7. Validation Strategy

### 7.1 Runtime validation

The kernel performs two classes of validation.

**Blocking structural validation:**

- JSON Schema and version conformance.
- Immutable asset digest and reference integrity.
- Part/pin/package/pad mapping integrity.
- Layer, coordinate, outline, drill, and polygon validity.
- Referential integrity and operation preconditions.

**Persistent diagnostics:**

- ERC: pin types, missing required connections, duplicate references, undeclared opens.
- Placement: board bounds, courtyard overlap, side/layer compatibility, keep-outs.
- DRC: copper clearance, edge clearance, width, annular ring, drill, via, mask, and silk rules.
- Connectivity: geometric conductive components, opens, shorts, dangling copper, and ratsnest.
- Fabrication: missing assembly metadata, invalid CPL transforms, unsupported output geometry.

Diagnostics are recomputed incrementally after each committed batch, with a deterministic full-project recomputation available for verification. `GET /projects/:id/checks` is the runtime source of truth.

### 7.2 Small conformance fixtures

Before IMIX, tiny synthetic projects test one contract at a time:

- Every SMD/PTH/NPTH pad and drill shape, including slots.
- Front/back placement transforms and rotations.
- Side-relative layer resolution.
- Lines, arcs, polygon rings, cutouts, and curved outlines.
- Mask/paste expansions and omitted paste on exposed pads.
- One-to-many pin/pad mapping and unmapped mechanical pads.
- Trace/via/region connectivity and deliberate open/short cases.
- Zone intent without copper versus an authored conductive region.
- BOM grouping and top/bottom CPL transforms.
- Gerber/Excellon round-trip semantics for each primitive.

These fixtures are exact, small, and easy to diagnose. Golden boards are integration tests, not substitutes for primitive-level tests.

### 7.3 Semantic fabrication validation

Generated fabrication output is validated through a test path independent of the exporter implementation:

1. Export the final Gerber/Excellon archive, BOM, and CPL.
2. Parse those generated files back into normalized geometry and records.
3. Compare the parsed result with the authored project and its declared manufacturing constraints.
4. Produce a machine-readable semantic report.

The Gerber/Excellon report must check:

- Valid syntax, deterministic archive membership, units, polarity, and layer functions.
- A closed outer profile, required cutouts, dimensions, and board registration.
- Presence and registration of copper pads, mask openings, paste apertures, PTH drills, NPTH drills, and slots.
- Reconstructed conductive components from actual plotted copper and plated drill spans.
- No conductive component containing pads from different expected nets.
- Exactly one conductive component per required net, except declared no-connects and explicitly allow-listed isolated copper.
- Minimum width, clearance, edge clearance, drill, and annular-ring rules on parsed output.
- Plane connectivity from plotted conductive regions, not merely zone metadata.

The BOM and CPL reports must check:

- Every non-DNP project part appears exactly as required.
- Grouping, quantities, values, packages, and assembly metadata are consistent with the project.
- Every assembled placement has the correct exported side, coordinate transform, and rotation offset.

This is **semantic equivalence**, not file equality. Trace paths, segment counts, via locations/counts, polygon tessellation, aperture numbering, Gerber command order, and unconstrained component placement may differ.

### 7.4 Golden-reference and external sanity checks

For a golden board, the upstream schematic, PCB views, and production archive establish design intent and useful manufacturing expectations. They do not provide geometry to import or replay. Comparison asks whether both outputs implement the same circuit, mechanical interface, stackup intent, and manufacturing result—not whether their copper pixels match.

The validation harness may run the same read-only semantic normalizer over both our generated fabrication bundle and the golden production bundle. It compares stable signatures such as layer functions, profile/outline, component and drill inventory, required mechanical interfaces, and electrical connected-component meaning where the final files expose enough identity. It must ignore route topology, raw coordinates of unconstrained parts, aperture IDs, polygon tessellation, and command order. Normalized golden geometry is test output only and must never be fed into project creation or operation replay.

A final archive should also be manually uploaded to a fabrication viewer such as the JLCPCB Gerber Viewer. That is a release sanity check only. The product does not call the viewer or KiCad, and automated acceptance does not depend on either.

---

## 8. Hard vs. Easy

| Tier | Items | Why |
|---|---|---|
| **EASY** | Typed JSON/reducer, HTTP resources, wiring projection, BOM CSV, basic ERC, immutable asset storage | Deterministic and conventional |
| **MEDIUM** | Coordinate transforms, CPL profiles, SVG/PNG board projections, Gerber/Excellon emission, operation replay | Spec-heavy but bounded by fixtures |
| **HARD** | Robust geometry predicates, spatial indexing, copper connectivity, DRC, manual region authoring, semantic Gerber parse-back, trustworthy footprints, concurrent editing | Precision and PCB-domain edge cases dominate |

The kernel keeps design judgment in the client, but validation cannot be hand-wavy. Hard behavior is proven with small conformance fixtures and a growing suite of golden boards, not by special-casing or geometrically cloning IMIX.

---

## 9. Build Order

Milestone 1 ends when the de novo IMIX workflow is green, but IMIX is not the first test written.

| # | Capability | Proof before moving on |
|---|---|---|
| 0 | **Freeze contracts** | Versioned JSON Schema/OpenAPI, integer coordinates, side transforms, asset identity, operation envelope, rule schema |
| 1 | **Conformance fixture harness** | Minimal projects for transforms, pads, drills, connectivity, and output round-trips |
| 2 | **Reducer + persistence + project API** | Atomic/idempotent operations, revisions, snapshots, history, project lease |
| 3 | **Circuit + immutable assets + ERC** | Multi-unit parts, explicit pin/pad mapping, no-connects, wiring SVG |
| 4 | **Board geometry + placement** | SMD/PTH/NPTH, slots, graphics, contours/cutouts, front/back transforms, board SVG |
| 5 | **Spatial index + routing checks** | Bounded queries, candidate probes, traces/vias, DRC, geometric connectivity, ratsnest |
| 6 | **Zone intent + explicit regions** | Manually authored planes participate correctly in DRC/connectivity; no fill engine |
| 7 | **BOM + CPL exporters** | Fixture-based parse-back and transform checks |
| 8 | **Gerber + Excellon exporter/checker** | Independent parse-back proves every supported primitive and semantic connectivity |
| 9 | **IMIX de novo integration** | Empty project → API-authored design → clean checks → semantic fab acceptance |
| 10 | **Browser editor** | Persistent UI actions issue the same public operation envelopes; no hidden path |

After IMIX, add golden boards that exercise different domains: larger analog designs, 2-layer MCU boards, USB, QFN packages, RF/module keep-outs, and higher component counts. Every old fixture remains in the regression suite.

---

## 10. Design Principles

1. **One API, two clients.** Humans and agents share the same persistent mutation surface.
2. **Checks and queries are the eyes.** Exact spatial/connectivity data matters more than a giant ASCII picture.
3. **Integer geometry, explicit transforms.** Coordinate ambiguity is a correctness bug.
4. **Immutable assets, explicit migrations.** Historical projects cannot change when a library changes.
5. **Revisioned operations over edit wars.** Optimistic concurrency plus optional project leases; no silent last-write-wins.
6. **Intermediate violations are representable.** Structural corruption is rejected; ordinary DRC problems are diagnosed unless strict mode is requested.
7. **Final files are tests.** Parse the emitted Gerber, drill, BOM, and CPL rather than trusting the exporter that wrote them.
8. **Semantic equivalence over geometric cloning.** Function, connectivity, mechanical constraints, and manufacturability are acceptance targets; exact tracks are not.
9. **No KiCad in the loop.** Reference projects may be inspected, never imported, converted, replayed, or used as a runtime oracle.
10. **No golden-board special cases.** IMIX is first in a growing test matrix.

---

## 11. Golden Board #1 — IMIX

### 11.1 Role of IMIX

IMIX is the first full integration test: a four-channel analog mixer on a Bread Modular tile. It exercises multi-unit op-amps, SMD parts, bottom-side THT potentiometers, four copper layers, audio/power nets, manually authored planes, and fabrication output without introducing MCU, USB, crystal, or RF constraints.

Reference locations:

- Upstream: `https://github.com/bread-modular/bread-modular`
- In-tree snapshot: `golden/bread-modular/`
- Board: `golden/bread-modular/modules/imix/`
- Production files: `golden/bread-modular/modules/imix/production/`

Descriptive facts from the reference:

| Fact | Reference value |
|---|---|
| Outline | 30.48 × 68.58 mm rectangle |
| Stackup | 4 copper layers, 1.6 mm FR4, 1 oz copper |
| Placed parts | 58 total: 54 top, 4 bottom |
| Footprint families used | 7 |
| Nets | 33 electrical nets plus an unconnected net |
| Reference routing | 311 track segments, 34 vias, 6 zones |
| Default rules | 0.2 mm clearance/track, 0.6 mm via, 0.3 mm drill |
| Production artifacts | BOM, CPL, designators, IPC-D-356, Gerber/drill ZIP |

The reference routing counts are descriptive only. They are not targets for an independently routed board.

### 11.2 How the reference may be used

A human or agent may **look at** the schematic, PCB, renders, and production files to understand:

- Circuit function, part choices, values, and pin-level connectivity.
- Board outline, stackup, connector/pot mechanical interface, and orientation.
- Footprint requirements and manufacturing conventions.
- The quality bar expected from a finished fabrication archive.

The milestone must not include:

- A KiCad parser, importer, converter, or extraction script.
- A generated JSON fixture derived from KiCad geometry.
- A replay of reference placements, tracks, vias, zone boundaries, or filled polygons.
- Point-for-point transcription of the reference route or plane fills.

The board starts empty and is rebuilt through the public API. Mechanically constrained locations may be measured or specified intentionally because they are interface requirements. Other placement and all routing are independent design decisions. Every resulting object must have an explicit authored operation in our log.

### 11.3 What “semantically equivalent to IMIX” means

| Concern | Acceptance rule |
|---|---|
| Circuit | Same four-channel mixer behavior; equivalent part/pin/net graph and declared no-connects |
| Inventory/BOM | Same required component inventory, values, packages, quantities, and DNP meaning; ordering may differ |
| Mechanical interface | Same board outline/stackup and required connector/pot mounting positions/orientations within declared mechanical tolerances |
| Other placement | May differ if courtyard, keep-out, assembly, and routing constraints pass |
| Routing | All required pads connect to the correct nets with no opens/shorts and clean DRC; path and via choices may differ |
| Planes | Ground/supply conductive regions exist on intended layers and are actually connected; polygon shape may differ |
| CPL | Must exactly represent our own placements under the JLCPCB export transform; it need not clone unconstrained reference placements |
| Gerber/drill | Must pass the semantic checks in §7.3 and represent the intended board; no pixel/command/segment parity required |
| Cosmetic output | Silk wording and polygon tessellation may differ when they do not affect assembly or safety |

`production/imix.zip`, `bom.csv`, and `positions.csv` are useful benchmarks. They are not byte-for-byte golden masters for independently placed or routed geometry.

### 11.4 IMIX output review

For an IMIX candidate:

1. Run internal ERC, DRC, route, and fab checks.
2. Export Gerber/Excellon, BOM, and CPL.
3. Parse the generated files through the independent semantic checker.
4. Compare the report with the manually curated IMIX circuit and mechanical requirements.
5. Normalize the reference production bundle through the same read-only checker and compare only the stable semantic signatures from §7.4.
6. Inspect the rendered layers and upload the final archive to a fab viewer for a clean external sanity check.

Known acceptable differences include route topology, segment/via count, copper-region shape, unconstrained placement, aperture numbering, command ordering, and cosmetic silk. Missing plane copper, incorrect connectivity, missing drills/pads, mechanical-interface movement, or a fabrication-rule violation is not an acceptable difference.

### 11.5 Roadmap after IMIX

Each board is another fixture, not a rewrite or an exception.

| # | Board | New pressure it adds |
|---|---|---|
| 1 | **IMIX** (`modules/imix`) | Analog, four layers, dual-side assembly, manually authored planes |
| 2 | **8bit** (`modules/8bit`) | First MCU, VQFN, two layers |
| 3 | **4mix** (`modules/4mix`) | Analog scale and hierarchical circuit organization |
| 4 | **16bit** (`modules/16bit`) | RP2350, QFN-60, USB-C, external flash |
| 5 | **32bit** (`modules/32bit`) | ESP32-S3 module, codec, four-layer digital constraints |

The suite may add other boards whenever they expose a missing general capability. Firmware remains out of scope.

---

## 12. Milestone 1 — Rebuild IMIX End-to-End

**Status:** plan only. No kernel, validator, or exporter is complete until this section is green.

**One-line definition of done:** starting from an empty project, an agent uses only the public HTTP API to author an independent, manufacturable IMIX implementation whose circuit, mechanical interface, and final fabrication files pass semantic acceptance without copied KiCad geometry.

### 12.1 In scope

- Versioned part types, multi-unit symbols, package bindings, and the footprint geometry needed by IMIX.
- The intended 58-part/33-net mixer circuit and explicit no-connects, authored through the API.
- Four-layer stackup, outline, mechanically constrained connector/pot placement, and independently chosen remaining placement.
- Agent-authored traces, vias, zone intents, and final ground/supply conductive regions.
- Exact spatial/candidate/connectivity queries plus internal ERC/DRC/route/fab diagnostics.
- Wiring and board projections as debugging aids, not parity targets.
- Gerber/Excellon, BOM, and CPL output.
- Independent parse-back and semantic reports for final fabrication files.
- A deterministic operation script/log that rebuilds the project from empty.

### 12.2 Out of scope

- Any KiCad parser, importer, geometry extractor, converter, or generated replay fixture.
- Copying the reference route, via locations, zone boundaries, or filled polygons.
- Exact Gerber geometry, command, segment, via-count, or pixel parity.
- An autorouter or automatic placement solver.
- An automatic zone-fill/pour engine; explicit regions are authored manually.
- Datasheet parsing, in-kernel AI, chat, MCP, authentication, or multi-tenant hosting.
- Later-board-only features such as USB differential-pair tuning or RF constraints.
- Firmware and nonessential front-panel artwork.

### 12.3 Automated acceptance

A reviewer can verify these without opening KiCad or the browser editor:

1. **De novo API authorship** — a recorded operation sequence creates the board from an empty project. It contains no imported or generated KiCad geometry and needs no privileged endpoint.
2. **Logical equivalence** — the circuit graph implements the intended IMIX mixer, all part-pin references resolve through explicit package bindings, and intentional opens are declared.
3. **Physical validity** — outline, stackup, holes, and mechanical-interface placements meet their declared tolerances; all other parts satisfy bounds, courtyard, and keep-out rules.
4. **Routing completeness** — every required net is one geometric conductive component, no component bridges different nets, manually authored plane regions connect correctly, and internal DRC has no non-allow-listed errors.
5. **Fabrication semantics** — parsed Gerber/Excellon passes §7.3; parsed BOM has the intended inventory; parsed CPL exactly matches the authored placements and export profile; stable semantic signatures agree with the reference production bundle as defined in §7.4.
6. **Determinism** — replay is idempotent, produces the same materialized snapshot and normalized exports, and stale-revision/duplicate-op behavior is tested.
7. **No hidden dependency** — the automated path invokes neither KiCad nor a fabrication website.

### 12.4 Manual release sanity check

After automated acceptance, inspect the board/layer render and upload the generated archive to a fabrication viewer. Record the result. This catches presentation or tooling surprises but does not replace the automated semantic report.

---

## 13. Explicit Non-Goals for v1

- An autorouter or automatic placement solver
- An automatic copper-pour/fill engine
- A datasheet parser
- An in-kernel AI model, chat interface, or MCP server
- Authentication or multi-tenant hosting
- Spatial edit locks before project-level leases prove insufficient
- A `.kicad_pcb` exporter or any KiCad runtime integration
- A KiCad importer/extractor or copied golden-board replay path
- Exact geometric parity with a golden route
- Kernel behavior specialized for IMIX
- Treating IMIX as sufficient coverage for MCU, USB, RF, or high-speed boards
