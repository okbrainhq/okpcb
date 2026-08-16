# DESIGN.md — PCB Design Tool for the AI-Agent Era

> **Status:** Agreed spec. This document is the single source of truth for the product.
> **Audience:** human contributors, AI agents, and anyone implementing the IMIX-first plan.
> **Golden board #1:** Bread Modular **IMIX v2.0.0** (`golden/bread-modular/modules/imix`).

---

## 1. Thesis

We are building a **web-hosted PCB design tool** for modular-synth electronics (Eurorack-scale boards, 4 layers, SMD, MCUs like RP2350 / ESP32). Both **AI agents** and **humans** interact with it, and agents primarily work **without vision**.

The core inversion that defines everything else:

> **The board is a DOCUMENT, not a canvas.**

A "dumb kernel" holds a typed board document, an HTTP JSON mutation API, validators, and exporters. There are **no AI models inside**, no chat, no MCP. The same REST surface is used by humans and agents alike.

> **If the UI can do it and `curl` cannot, the design is wrong.**

Everything a human can do in the browser must be expressible as a JSON HTTP request. Every view a human "sees" must be expressible as a JSON response an agent can read.

---

## 2. Two Views of the Board — Wiring & Routing

Like KiCad, one board is understood through **two complementary views**. They are not two documents — they are two faces of the same part-and-net graph.

### 2.1 Wiring view (schematic)

- **What it shows:** how components are electrically connected — the logical graph.
- A component is a **symbol** with a **name** (reference designator, e.g. `U1`, `R4`) and a set of **pins** (`1..8` with names `OUTA`, `INA-`, `V+`).
- A connection is a **net**: a named set of pins (`IN_1 = INPUT1.1, R4.2, R8.1`).
- It knows nothing about board position, copper layers, or physical pads. Pure connectivity.
- Projection: `GET /render/wiring.svg`.

### 2.2 Routing view (board / copper)

- **What it shows:** where components physically sit and how their pads are joined in copper.
- A component is a **footprint**: physical geometry — **through-hole (THT) pads + holes** or **SMD pads** — at a real placement `(x, y, rotation, side)`.
- A connection is **copper**: traces (polylines on one layer), vias (plated holes joining layers), and pours (zones).
- It has **multiple copper layers** (`F.Cu / In1.Cu / In2.Cu / B.Cu`); one net from the wiring view becomes a path of traces + vias across layers.
- Projections: `GET /render/board.svg`, `GET /render/board.png`, `GET /render/occupancy.ascii`.

### 2.3 The link — one part, two faces

The same part instance has a face in each view, and the **part type** supplies both:

| | Wiring view | Routing view |
|---|---|---|
| Component unit | **symbol** (named pins) | **footprint** (pads / holes) |
| Part instance `U1` | `circuit.parts[U1]` + `circuit.pins[U1.1 … U1.8]` | `board.placements[U1]` + the footprint's pads |
| Connection `IN_1` | `circuit.nets[IN_1]` = list of pins | `board.copper` traces/vias owned by `IN_1` |
| Wire endpoint | a **pin** | a **pad** |
| Stored in | `circuit` | `board` |

- `POST /part-types` authors the wiring face (`symbol.pins`); `POST /footprints` authors the routing face (`pads` / `holes`); a part instance binds the two together.
- The kernel keeps them consistent: every pin maps to a pad (by pad number), and every wiring net must be realized in copper — enforced via `route.unrouted_nets` and `GET /ratsnest`.
- Workflow: author the **wiring view first** (what connects to what), then the **routing view** (where it sits and how copper connects it). The net name is the thread between them.

---

## 3. Non-Negotiable Decisions (Agreed & Final)

1. **One document, layers of meaning.** A project is a single typed document:
   - `circuit` — parts, pins, nets (the logical schematic graph)
   - `board` — outline, stackup, placements, copper (the physical realization)
   - `fab` — LCSC part numbers, DNP flags, rotation offsets (manufacturing reality)

   The kernel has no brain and does not store purpose, goals, or notes. A project may have a short `name` for listing; that is a label, not a notebook.

2. **Parts are files, not a menu.** A part type is JSON with `symbol` (pins), `footprint` (pads/holes/silk/courtyard), and `fab` (lcsc, rotation_offset, dnp). Agents author parts via `POST /part-types` and `POST /footprints`. The kernel **validates geometry only** — it never invents parts. Shipped parts are **samples, not an allowed set**. Datasheet parsing is **not** a kernel feature.

3. **Views are projections, never stored.** Wiring SVG, board SVG/PNG, occupancy ASCII are all derived on the fly. The p5/canvas browser client sends the **same HTTP ops** as agents. There is no separate "UI state" that diverges from the document.

4. **Checks are the eyes.** `GET /checks` returns structured `erc` / `drc` / `route` / `fab` envelopes. `GET /copper`, `GET /ratsnest`, `GET /parts`, `GET /nets` replace vision. Copper goes **in**, validation comes **out** — traces and vias are authored directly by the agent (see §4.4). Net classes (audio/power/usb) carry layer preferences; GND/power planes are **pours, not routed nets**.

5. **No KiCad dependency.** KiCad files are a **read-only reference** — we peek at them to extract components and wiring (netlist), then do everything else (placement, routing, export) in our own system. The product never invokes KiCad at runtime, exports no `.kicad_pcb`, and has no "KiCad oracle."

6. **Fab output is JLCPCB-ready.** The only file exports are **Gerber** (RS-274X + Excellon drill), **BOM** (CSV), and **CPL** (placement CSV). Validation is done against the IMIX production files (§11) using **visual inspection**, the **JLCPCB Gerber Viewer**, and (optionally) a standalone KiCad DRC run as an offline cross-check — none of which are a runtime dependency.

7. **Build order.** See §9. **Milestone 1 is designing IMIX end-to-end** (§12).

8. **Never write:** a brain, an autorouter, a pour engine, a datasheet parser.

---

## 4. Architecture

### 4.1 System Overview

```
                          ┌─────────────────────────────────────────────┐
                          │                 BROWSER CLIENT              │
                          │        (p5.js / canvas, human-facing)       │
                          │                                             │
                          │   renders: wiring SVG · board SVG · PNG     │
                          │   occupancy ASCII · check overlays          │
                          │                                             │
                          │   BUT issues the SAME HTTP JSON ops as      │
                          │   an agent. No privileged UI path.          │
                          └──────────────────────┬──────────────────────┘
                                                 │  HTTP + JSON (REST)
                                                 ▼
        ┌─────────────────────────────────────────────────────────────────────┐
        │                                                                     │
        │                      DUMB KERNEL (the product)                      │
        │                                                                     │
        │   ┌───────────────┐  ┌───────────────┐  ┌────────────────────────┐  │
        │   │  Board         │  │  Validators    │  │  Exporters             │  │
        │   │  Document      │  │  (internal     │  │  Gerber · BOM · CPL    │  │
        │   │  (typed JSON)  │  │   checks)      │  │                        │  │
        │   └───────────────┘  └───────────────┘  └────────────────────────┘  │
        │                                                                     │
        │   Append-only op log (history) · locks · HTTP JSON mutation API     │
        │                                                                     │
        └─────────────────────────────────────────────────────────────────────┘

  Routing is NOT a separate component. The AI agent (or a human in the p5
  client) authors traces and vias directly through copper ops. There is no
  autorouter and no external tool in the loop.
```

The kernel is **self-contained**: it stores, mutates, validates, and exports. The only things it reads from the outside are the reference KiCad files (`golden/...`), which a human/agent uses to author the document by hand — that read is a one-time input, not a runtime integration.

### 4.2 Seams (dependencies are adapters)

Every external dependency lives behind a **seam** — an interface we can swap without touching the kernel.

| Adapter | Seam | Direction | Notes |
|---------|------|-----------|-------|
| p5/SVG view | `GET /render/*` → SVG/PNG/ASCII | out | projections, never stored |
| Gerber/drill exporter | `GET /export/gerber` | out | RS-274X + Excellon |
| BOM exporter | `GET /export/bom` | out | JLCPCB columns |
| CPL exporter | `GET /export/cpl` | out | JLCPCB rotation offsets |
| JLCPCB Gerber Viewer | upload for visual check | external | validation tool only, not a product seam |

Routing is **deliberately absent** from this table: the agent authors copper directly (see §4.4). There is no routing solver and no routing seam. KiCad has no seam either — it is reference material, not a dependency.

### 4.3 What the kernel is NOT

- No chat / conversational agent
- No MCP server
- No ML model
- No autorouter
- No pour engine (v1)
- No datasheet parser
- No "allowed parts" menu enforcement
- No KiCad invocation, `.kicad_pcb` interchange, or oracle

### 4.4 Manual routing — the agent is the router

We do **not** auto-route. Traces and vias are authored directly by the AI agent (or a human in the p5 client) through ordinary copper ops — the same way a person draws in a vector editor, one segment at a time. The kernel never invents copper: it stores what is authored, shows it back, and validates it.

The routing loop an agent runs:

1. **Read state.** `GET /nets` (what must connect), `GET /copper` (what is already drawn), `GET /ratsnest` (remaining airwires — the unrouted pad-to-pad stubs), `GET /render/occupancy.ascii` (where there is room), and `GET /render/board.svg` / `board.png` (the picture).
2. **Draw.** `POST /copper/traces` (a path of points on a layer, a net, a width) and `POST /copper/vias` (a position, a drill size, the layers it connects).
3. **Validate.** Every op is DRC-checked internally on write (clearance, track width, via size); `GET /checks` reports it.
4. **Repeat** until `route.unrouted_nets` is empty (except declared no-connects).

The contract is **"copper in, validation out."** Routing judgment lives in the agent (and, for a human, in the mouse hand); the kernel supplies the canvas, the ruler, and the red pen. Net classes still matter: `audio` / `power` / `usb` carry layer preferences and default widths/clearances, which the DRC enforces. GND / power planes remain **pours** (zone geometry authored, filled later); they are not routed nets.

---

## 5. Document Schema

### 5.1 Project Document (top level)

```json
{
  "id": "proj_8f3a2c",
  "schema_version": 1,
  "name": "IMIX",
  "circuit": {
    "parts": [
      { "id": "U1", "part_type_id": "pt_mcp6002_soic8", "value": "MCP6002-xSN", "reference": "U1" }
    ],
    "pins": [
      { "id": "U1.1", "part_id": "U1", "pin_number": "1", "name": "OUTA" }
    ],
    "nets": [
      { "id": "net_audio_in_1", "name": "IN_1", "net_class": "audio", "pins": ["INPUT1.1", "R4.2", "R8.1"] }
    ],
    "net_classes": [
      { "id": "audio", "layer_preference": ["F.Cu", "B.Cu"] },
      { "id": "power", "layer_preference": ["In1.Cu", "In2.Cu"] }
    ]
  },
  "board": {
    "outline": {
      "units": "mm",
      "polygon": [[0, 0], [40, 0], [40, 100], [0, 100]]
    },
    "stackup": {
      "layers": ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"],
      "copper_weight_oz": 1,
      "board_thickness_mm": 1.6
    },
    "placements": [
      { "part_id": "U1", "position": { "x": 20.0, "y": 30.0 }, "rotation": 0, "side": "F" }
    ],
    "copper": { "traces": [], "vias": [], "pours": [] }
  },
  "fab": {
    "lcsc": [
      { "part_id": "U1", "lcsc_part": "", "dnp": false, "rotation_offset": 0 }
    ]
  },
  "locks": {
    "owned_by": "agent:board-layout-v3",
    "regions": [{ "owner": "human:arunoda", "bbox": [[0, 0], [20, 100]] }],
    "expires_at": "2026-08-14T08:00:00Z"
  },
  "history": [
    {
      "op_id": "op_001",
      "author": "agent:board-layout-v3",
      "ts": "2026-08-14T07:00:00Z",
      "type": "place_part",
      "payload": { "part_id": "U1", "position": { "x": 20.0, "y": 30.0 } }
    }
  ]
}
```

### 5.2 Part Type (a file, not a menu item)

```json
{
  "id": "pt_mcp6002_soic8",
  "name": "MCP6002 dual op-amp",
  "manufacturer": "Microchip",
  "category": "amplifier",
  "symbol": {
    "pins": [
      { "number": "1", "name": "OUTA", "type": "output" },
      { "number": "2", "name": "INA-", "type": "input" },
      { "number": "3", "name": "INA+", "type": "input" },
      { "number": "4", "name": "V-", "type": "power_in" },
      { "number": "8", "name": "V+", "type": "power_in" }
    ]
  },
  "footprint_id": "fp_soic8_ep",
  "fab": { "lcsc": "", "rotation_offset": 0, "dnp": false }
}
```

### 5.3 Footprint (geometry, kernel-validated)

```json
{
  "id": "fp_soic8_ep",
  "name": "SOIC-8-1EP",
  "units": "mm",
  "pads": [
    {
      "number": "1",
      "shape": "rect",
      "center": { "x": -3.81, "y": -1.905 },
      "size": { "w": 0.6, "h": 1.5 },
      "layers": ["F.Cu", "F.Mask", "F.Paste"]
    }
  ],
  "holes": [],
  "silk": { "lines": [], "arcs": [] },
  "courtyard": { "polygon": [[-4.5, -3.3], [4.5, -3.3], [4.5, 3.3], [-4.5, 3.3]] }
}
```

> The kernel validates footprint **geometry only** (pad/hole/silk/courtyard coherence, units, layer names). Electrical correctness is checked by internal ERC and, ultimately, by matching the IMIX reference.

### 5.4 Checks Envelope (`GET /checks`)

```json
{
  "project_id": "proj_8f3a2c",
  "generated_at": "2026-08-14T07:29:00Z",
  "erc": { "status": "pass", "warnings": [], "errors": [] },
  "drc": {
    "status": "fail",
    "errors": [
      { "code": "DRC_CLEARANCE", "a": "U1.1", "b": "R1.2", "distance_mm": 0.18, "min_clearance_mm": 0.2 }
    ]
  },
  "route": { "status": "incomplete", "unrouted_nets": ["net_audio_in_2"], "airwires": 3, "vias": 12, "total_trace_mm": 402.1 },
  "fab": { "status": "warn", "missing_lcsc": ["C2"], "dnp_parts": ["R9"], "rotation_fixture": "pass" }
}
```

All checks are computed in-kernel. There is no `POST /checks/run` and no external oracle — internal checks are the only runtime validation. Final fab-file correctness is confirmed offline against the reference (§7).

### 5.5 Copper — traces and vias (the routing)

`board.copper` is what the agent draws. It is read via `GET /copper`, authored via `POST /copper/traces` and `POST /copper/vias`, and rendered via the board SVG/PNG/occupancy projections.

```json
{
  "copper": {
    "traces": [
      {
        "id": "tr_001",
        "net_id": "net_audio_in_1",
        "layer": "F.Cu",
        "width_mm": 0.2,
        "points": [[20.0, 30.0], [25.0, 30.0], [25.0, 35.0]]
      }
    ],
    "vias": [
      {
        "id": "via_001",
        "net_id": "net_audio_in_1",
        "position": { "x": 25.0, "y": 35.0 },
        "size_mm": 0.6,
        "drill_mm": 0.3,
        "layers": ["F.Cu", "B.Cu"]
      }
    ],
    "pours": []
  }
}
```

A trace is a polyline on one copper layer, owned by one net. A via is a plated hole joining two or more copper layers, owned by one net. Pours (zone geometry + fill) are deferred (§9 row 6). Every trace/via is DRC-checked on write and appears in `GET /checks.drc` when it violates a rule.

---

## 6. API Surface

### 6.1 Conventions

- Base: `http://localhost:<port>/api/v1` (v1 is **local-only**).
- All bodies JSON; all responses JSON.
- Mutations append to `history` (op log).
- **No authentication in v1.** The web app and the API are trusted local processes. Do not implement login, API keys, JWT, CORS-as-auth, or `401/403`. `locks.owned_by` / history `author` strings are **labels** (`human:arunoda`, `agent:board-layout-v3`), not verified identities.
- Status codes we *do* use: `409` for lock conflicts; `422` for validation failure (with structured errors); `404` for unknown ids.
- When (if) this is ever hosted beyond localhost, auth is a new milestone — not a silent add-on to existing endpoints.

### 6.2 Endpoints

| Method | Path | Purpose |
|--------|------|---------|
| `POST` | `/projects` | create project (optional `name`) |
| `GET` | `/projects/:id` | read full document |
| `POST` | `/projects/:id/ops` | append operation(s) to op log |
| `GET` | `/projects/:id/history` | read append-only op log |
| `POST` | `/part-types` | author a part type |
| `GET` | `/part-types/:id` | read a part type |
| `POST` | `/footprints` | author a footprint |
| `GET` | `/footprints/:id` | read a footprint |
| `GET` | `/parts` | list parts (replaces vision) |
| `GET` | `/nets` | list nets + net classes |
| `POST` | `/nets/:id/class` | set net class / layer preference |
| `POST` | `/placements` | place/move/rotate parts |
| `GET` | `/board/outline` | read outline + stackup |
| `POST` | `/board/outline` | set outline/stackup |
| `GET` | `/copper` | read copper (traces/vias/pours) — replaces vision |
| `POST` | `/copper/traces` | author trace segments (path + width + layer + net) |
| `DELETE` | `/copper/traces/:id` | remove a trace |
| `POST` | `/copper/vias` | author vias (position + drill + layers + net) |
| `DELETE` | `/copper/vias/:id` | remove a via |
| `GET` | `/ratsnest` | airwires for unrouted nets — replaces vision |
| `GET` | `/checks` | erc/drc/route/fab envelopes (internal) |
| `GET` | `/render/wiring.svg` | wiring SVG projection |
| `GET` | `/render/board.svg` | board SVG projection |
| `GET` | `/render/board.png` | board PNG projection |
| `GET` | `/render/occupancy.ascii` | occupancy ASCII projection |
| `GET` | `/export/gerber` | Gerber RS-274X + Excellon drill |
| `GET` | `/export/bom` | BOM CSV (JLCPCB columns) |
| `GET` | `/export/cpl` | CPL CSV (JLCPCB rotation offsets) |
| `POST` | `/locks` | acquire/release locks |
| `GET` | `/locks` | list active locks |

### 6.3 Mutation semantics

Every mutation is an **op** in the log:

```json
{ "type": "place_part", "part_id": "U1", "position": { "x": 20.0, "y": 30.0 }, "rotation": 0, "side": "F" }
```

Routing is authored as ordinary ops too:

```json
{ "type": "add_trace", "id": "tr_001", "net_id": "net_audio_in_1", "layer": "F.Cu", "width_mm": 0.2, "points": [[20.0, 30.0], [25.0, 30.0], [25.0, 35.0]] }
```

```json
{ "type": "add_via", "id": "via_001", "net_id": "net_audio_in_1", "position": { "x": 25.0, "y": 35.0 }, "size_mm": 0.6, "drill_mm": 0.3, "layers": ["F.Cu", "B.Cu"] }
```

- Ops are **append-only** and idempotent by `op_id` (agents retry safely).
- Locks prevent concurrent human+agent edit wars; `409` on conflict, not silent last-write-wins.

---

## 7. Validation Strategy

### 7.1 Internal checks (always on, runs on every op)

The kernel computes all runtime checks itself. No external tool is invoked.

- schema conformance · footprint geometry validity
- net class sanity · pin/part reference integrity
- ERC (wiring) · placement bounds
- trace/via clearance · track width / via size rules
- connectivity (airwire count / ratsnest)

`GET /checks` is the single source of truth for runtime validation. It catches most issues cheaply and gives fast feedback during routing.

### 7.2 Fab-file validation (offline, against the IMIX reference)

The Gerber / BOM / CPL exporters are correct **only when their output matches the IMIX production files** (`golden/bread-modular/modules/imix/production/`). This is an offline, human-driven confirmation — not a runtime dependency:

1. **Visual inspection** — render our exported Gerbers (and board PNG) and eyeball them against the reference layers / reference renders.
2. **JLCPCB Gerber Viewer** — upload our Gerber set to the free viewer ([jlcpcb.com/RGE](https://jlcpcb.com/RGE)) and confirm it renders and analyzes cleanly, matching the reference board.
3. **Optional KiCad DRC cross-check** — a standalone `kicad-cli pcb drc` run on the reference `.kicad_pcb` (and, if we ever emit one, ours) can be used as an offline sanity check. It is a manual tool, never wired into the product.

The IMIX production files are the ground truth:

```
golden/bread-modular/modules/imix/production/
  bom.csv           JLCPCB-style grouped BOM
  positions.csv     CPL (Mid X/Y, Rotation, Layer)
  designators.csv   one designator per line
  netlist.ipc       IPC-D-356
  imix.zip          Gerbers + Excellon drill
```

---

## 8. Hard vs. Easy (Frontier-Model-Aware)

| Tier | Items | Why |
|------|-------|-----|
| **EASY** | REST/JSON store · SVG views · BOM CSV · wiring ERC · package generators | Well-trodden, deterministic, testable |
| **MEDIUM** | Gerber RS-274X + Excellon drill · CPL rotation offsets | Spec-heavy but stable, fixtures exist |
| **HARD** | Copper pours · routing geometry (clearance/width/connectivity) · fab folklore · datasheet-correct footprints · concurrent human+agent merging (op log + locks) | Requires judgment, accumulated domain knowledge, and concurrency discipline |

**Frontier-model awareness:** the "easy" tier is the kind of thing models already do well — deterministic, well-documented, self-testable. The "hard" tier is where domain folklore and judgment live. We keep the kernel dumb and put the judgment in the agent; we validate the hard parts by matching the IMIX reference, not by re-deriving them.

---

## 9. Build Order

Kernel capabilities grow in this order. **Product acceptance is Milestone 1: design IMIX end-to-end** (§12). Each row is a capability the IMIX document needs; IMIX is the fixture that proves the row.

| # | Capability | What IMIX forces us to prove |
|---|------------|------------------------------|
| 1 | **Doc + HTTP + ERC + wiring SVG** | 58 placed parts, 33 nets, pin/part integrity, wiring projection of the 4-channel mixer graph |
| 2 | **Footprints + preview + place + board SVG** | 7 footprint types, dual-side place, 30.48 × 68.58 mm outline |
| 3 | **BOM + CPL** | Match `production/bom.csv` columns/grouping and `production/positions.csv` Mid X/Y/Rotation/Layer |
| 4 | **Trace/via model + pad DRC + ratsnest** | 311 segments, 34 vias, 0.2 mm track / 0.2 mm clearance / 0.6 mm via / 0.3 mm drill |
| 5 | **Gerber + drill** | 4-layer RS-274X + PTH/NPTH Excellon, diffed against `production/imix.zip` |
| 6 | **Pours (last, or never in v1)** | IMIX inner-layer `GND` (In1.Cu) and `V_SUPPLY` (In2.Cu) zones; may be a known gap — a pour engine is not a v1 feature |

After Milestone 1, the same ladder is re-run against later golden boards (8bit → 4mix → 16bit → 32bit).

---

## 10. Design Principles

1. **One API, two clients.** Humans and agents share the exact same REST surface. Divergence is a bug.
2. **Checks are the eyes.** Structured check envelopes replace vision for agents. `GET /checks`, `GET /copper`, `GET /ratsnest`, `GET /parts`, `GET /nets` are how an agent "sees" the board.
3. **Locks over undo-wars.** Append-only op log + locks, not last-write-wins merging.
4. **Recipes over genius.** Shipped parts are samples; geometry is validated, never invented. No datasheet parser in-kernel.
5. **Fab files are tests.** JLCPCB BOM/CPL/Gerber output is verified against the IMIX reference, not an afterthought.
6. **No KiCad in the loop.** KiCad is reference material we read; the product stands alone.
7. **Every exporter is guilty until IMIX matches.** No exporter ships without matching the IMIX production files.

---

## 11. Golden Board — IMIX

We validate the exporters against the **Bread Modular KiCad projects**.

- **Upstream repo:** https://github.com/bread-modular/bread-modular
- **In-tree reference copy:** `golden/bread-modular/` (file snapshot of the upstream tree)
- **IMIX path:** `golden/bread-modular/modules/imix/` (module version **2.0.0**)

IMIX is **golden board #1**. Nothing in the kernel is "done" until an agent (or `curl`) can author IMIX as a typed document and the exporters match the IMIX production set. Later boards only add complexity; they do not replace IMIX.

### 11.1 What IMIX actually is

A 4-channel analog mixer (inverting buffers into a summing amp + Vmid bias) on a standard Bread Modular tile. No MCU, no USB, no crystal, no RF — which is why it is first: it stresses the document, footprints, dual-side THT pots, 4-layer stackup, audio/power nets, and fab exporters, without digital-domain folklore.

| Fact | Value (from the reference files) |
|------|----------------------------------|
| Outline | rectangle **30.48 × 68.58 mm** |
| Stackup | **4 layers** `F.Cu` / `In1.Cu` / `In2.Cu` / `B.Cu`, 1.6 mm FR4, 1 oz copper |
| Placed parts | **58** (54 top, 4 bottom) |
| Unique footprints | **7** |
| Nets | **33** electrical nets + net 0 (no-connect) |
| Copper | **311** track segments, **34** vias, **6** zones (`GND` on In1.Cu, `V_SUPPLY` on In2.Cu) |
| Default netclass | clearance **0.2 mm**, track **0.2 mm**, via **0.6 / 0.3 mm** |
| Production | `bom.csv`, `positions.csv`, `designators.csv`, `netlist.ipc`, `imix.zip` |

### 11.2 Where components and wiring come from

We **peek at the KiCad files** to author the document — they are reference input, not a runtime dependency:

```
golden/bread-modular/modules/imix/
  imix.kicad_sch    schematic → the wiring (nets, pins, part values)
  imix.kicad_pcb    board → footprints, placements, copper, stackup
  imix.kicad_pro    netclass / DRC defaults
```

- The **schematic** gives us the part types, values, and the net-to-pin connectivity.
- The **PCB** gives us footprint geometry (embedded in the file — there are no standalone `.kicad_mod` files in the IMIX module), placements, the outline, and the reference copper.
- Routing itself is done in **our system** (§4.4), not copied from KiCad; the reference copper is the acceptance bar, not the source.

Everything else — placement, routing, and all exports — happens through our own HTTP API. No `.kicad_pcb` is produced and no KiCad binary is invoked.

### 11.3 Validation of our output against IMIX

Produce our Gerber / BOM / CPL, then confirm against the reference using the tools in §7.2:

- **BOM** → match `production/bom.csv` (columns `Designator,Footprint,Quantity,Value` + grouping; the `LCSC Part #` column is empty in the reference, so it may be empty in ours).
- **CPL** → match `production/positions.csv` (Designator, Mid X, Mid Y, Rotation, Layer; `top`/`bottom`).
- **Gerber** → match `production/imix.zip` members by layer function (Edge.Cuts, F.Cu, In1.Cu, In2.Cu, B.Cu, F/B Mask, F/B Paste, PTH/NPTH drill).
- **Visual** → render our layers and compare with the reference renders; upload to the JLCPCB Gerber Viewer for a clean-render/analysis check.

Known acceptable gaps (record them; do not silently expand scope): inner-layer pour fills (no pour engine in v1), cosmetic silk/fab text, and LCSC numbers (reference is blank).

### 11.4 Roadmap after IMIX

Same tile outline (30.48 × 68.58 mm) unless noted. Each board is a new golden fixture, not a rewrite of the kernel.

| # | Board | Why it is next |
|---|-------|----------------|
| 1 | **IMIX** (`modules/imix`) | Analog-only, 4-layer, production complete — **Milestone 1** |
| 2 | **8bit** (`modules/8bit`) | First MCU (ATtiny1616 VQFN-20), 2-layer |
| 3 | **4mix** (`modules/4mix`) | Analog scale-up, ~167 parts, hierarchical schematic |
| 4 | **16bit** (`modules/16bit`) | RP2350 QFN-60 + USB-C + flash, 2-layer |
| 5 | **32bit** (`modules/32bit`) | ESP32-S3 module + codec, 4-layer digital |

Firmware in-tree is **out of scope** for the PCB tool — only the board document matters.

---

## 12. Milestone 1 — Design IMIX end-to-end with our tool

**Status:** plan only. Do not treat any kernel/exporter as complete until this section is checkable and green.

**One-line DoD:** an agent, using only the HTTP JSON API (no privileged UI, no hand-edited KiCad), authors the IMIX board document and the exporters match the IMIX reference.

### 12.1 In scope

- Author IMIX `circuit` / `board` / `fab` via `POST /projects`, `POST /part-types`, `POST /footprints`, `POST /projects/:id/ops`, `POST /placements`, `POST /board/outline`, `POST /nets/:id/class`. Local, **no auth**.
- All part types, 7 footprints, 58 parts, 33 nets, outline/stackup, and 58 placements from §11.
- Internal ERC/DRC/route/fab via `GET /checks`.
- `GET /export/gerber`, `GET /export/bom`, `GET /export/cpl`.
- Wiring SVG / board SVG / occupancy ASCII projections (not a parity target).

### 12.2 Out of scope

- A pour engine (import reference zone geometry or accept the In1/In2 known gap).
- An autorouter producing a *better* IMIX than the reference.
- LCSC numbers, datasheet parsing, chat, MCP, a brain.
- 8bit / 4mix / 16bit / 32bit (later golden-board milestones).
- Firmware, front-panel art beyond what the PCB silk already encodes.

### 12.3 Definition of done

A reviewer can tick these without opening a GUI:

1. **Document completeness** — the document contains exactly the 58 parts, 7 footprints, 33 nets, outline/stackup, and placements matching `imix.kicad_pcb` (within **0.01 mm / 0.1°**).
2. **Checks** — `GET /checks` `erc.status` is `pass`/`warn` with only allow-listed warnings; `route.unrouted_nets` is empty except the INPUT1.5 no-connect; internal DRC is clean.
3. **Export parity** — `GET /export/bom` matches `bom.csv`; `GET /export/cpl` matches `positions.csv` (**0.01 mm / 0.1°**, `top`/`bottom`); `GET /export/gerber` matches `imix.zip` by layer function (In1/In2 may be a pour known gap).
4. **API-only authorship** — a recorded op log (or a script of `curl` calls) recreates the document from an empty project; replaying is idempotent. No step requires the p5 client or KiCad.

---

## 13. Explicit Non-Goals (v1)

- ❌ An autorouter (routing is authored by the agent via copper ops, validated by DRC)
- ❌ A pour engine (deferred to last, or never in v1)
- ❌ A datasheet parser
- ❌ A "brain" / in-kernel AI model
- ❌ Chat or MCP interface
- ❌ Authentication / multi-tenant hosting (v1 is localhost, no `401/403`)
- ❌ A `.kicad_pcb` exporter or any KiCad runtime integration / oracle
- ❌ Closing 8bit / 4mix / 16bit / 32bit before IMIX is green
