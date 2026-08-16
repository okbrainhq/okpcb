# DESIGN.md — PCB Design Tool for the AI-Agent Era

> **Status:** Agreed spec. This document is the single source of truth for the product.
> **Audience:** human contributors, AI agents, and anyone implementing the IMIX-first golden-board plan in §10–§11.
> **Validator #1:** Bread Modular **IMIX v2.0.0** (`golden/bread-modular/modules/imix`). Designing IMIX end-to-end with this tool is Milestone 1.

---

## 1. Thesis

We are building a **web-hosted PCB design tool** for modular-synth electronics (Eurorack-scale boards, 4 layers, SMD, MCUs like RP2350 / ESP32). Both **AI agents** and **humans** interact with it, and agents primarily work **without vision**.

The core inversion that defines everything else:

> **The board is a DOCUMENT, not a canvas.**

A "dumb kernel" holds a typed board document, an HTTP JSON mutation API, validators, and exporters. There are **no AI models inside**, no chat, no MCP. The same REST surface is used by humans and agents alike.

> **If the UI can do it and `curl` cannot, the design is wrong.**

Everything a human can do in the browser must be expressible as a JSON HTTP request. Every view a human "sees" must be expressible as a JSON response an agent can read.

---

## 2. Non-Negotiable Decisions (Agreed & Final)

These decisions are encoded and must not be re-litigated:

1. **One document, layers of meaning.** A project is a single typed document with these layers:
   - `circuit` — parts, pins, nets (the logical schematic graph)
   - `board` — outline, stackup, placements, copper (the physical realization)
   - `fab` — LCSC part numbers, DNP flags, rotation offsets (manufacturing reality)

The kernel has no brain and does not store purpose, goals, or human/agent notes. A project may have a short `name` for listing; that is a label, not a notebook.

2. **Parts are files, not a menu.** A part type is JSON with `symbol` (pins), `footprint` (pads/holes/silk/courtyard), and `fab` (lcsc, rotation_offset, dnp). Agents author parts via `POST /part-types` and `POST /footprints`. The kernel **validates geometry only** — it never invents parts. Shipped parts are **samples, not an allowed set**. Datasheet parsing is **not** a kernel feature.

3. **Views are projections, never stored.** Wiring SVG, board SVG/PNG, occupancy ASCII are all derived on the fly. The p5/canvas browser client sends the **same HTTP ops** as agents. There is no separate "UI state" that diverges from the document.

4. **Checks are the eyes.** `GET /checks` returns structured `erc` / `drc` / `route` / `fab` envelopes. `GET /copper`, `GET /ratsnest`, `GET /parts`, `GET /nets` replace vision. Copper goes **in**, validation comes **out** — traces and vias are authored directly by the agent (see §3.4). Net classes (audio/power/usb) carry layer preferences; GND/power planes are **pours, not routed nets**.

5. **Validation strategy.** Fast internal kernel checks + **KiCad CLI as trusted oracle** (`kicad-cli sch erc` / `pcb drc --format json`). The first real exporter is `.kicad_pcb` (the "interchange tax"). **IMIX is golden board #1** — no geometry or fab exporter ships until it matches IMIX production files. Later boards (8bit → 4mix → 16bit → 32bit) only extend that harness. **JLCPCB is a rules + file-format test suite** (BOM columns, CPL rotation per-part offset fixtures). Pin the KiCad version in CI; run KiCad in Docker.

6. **Hard vs easy (frontier-model-aware).** See §7.

7. **Build order.** See §8.

8. **Never write:** a brain, an autorouter, a pour engine, a datasheet parser.

---

## 3. Architecture

### 3.1 System Overview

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
        │   │  Document      │  │  (internal     │  │  (projections & files) │  │
        │   │  (typed JSON)  │  │   + checks)    │  │                        │  │
        │   └───────────────┘  └───────────────┘  └────────────────────────┘  │
        │                                                                     │
        │   Append-only op log (history) · locks · HTTP JSON mutation API     │
        │                                                                     │
        └───────┬───────────────────────────────┬───────────────────────────────┘
                │ (seam)                        │ (seam)
                ▼                               ▼
        ┌───────────────┐               ┌───────────────┐
        │  KiCad CLI    │               │  JLCPCB       │
        │  (trusted     │               │  rules/format │
        │   oracle)     │               │  test suite   │
        │  Docker,      │               │  BOM/CPL      │
        │  pinned ver   │               │  fixtures     │
        └───────────────┘               └───────────────┘

  Routing is NOT a seam. The AI agent (or a human in the p5 client) authors
  traces and vias directly through copper ops. There is no autorouter.
```

### 3.2 Seams (dependencies are adapters)

Every external dependency lives behind a **seam** — an interface we can swap without touching the kernel.

| Adapter | Seam | Direction | Notes |
|---------|------|-----------|-------|
| p5/SVG view | `POST /render/*` → SVG/PNG/ASCII | out | projections, never stored |
| KiCad CLI | `kicad-cli sch erc` / `pcb drc` | in | trusted oracle, JSON `--format json` |
| `.kicad_pcb` exporter | `GET /export/kicad` | out | interchange tax; first real exporter |
| Gerber/drill exporter | `GET /export/gerber` | out | RS-274X + Excellon |
| BOM/CPL exporter | `GET /export/bom` / `GET /export/cpl` | out | JLCPCB format fixtures |

Routing is **deliberately absent** from this table: the agent authors copper directly (see §3.4). There is no routing solver and no routing seam.

### 3.3 What the kernel is NOT

- No chat / conversational agent
- No MCP server
- No ML model
- No autorouter
- No pour engine (v1)
- No datasheet parser
- No "allowed parts" menu enforcement

The kernel is deliberately dumb: it stores, mutates, validates, and exports a typed document.

### 3.4 Manual routing — the agent is the router

We do **not** auto-route. Traces and vias are authored directly by the AI agent (or a human in the p5 client) through ordinary copper ops — the same way a person draws in a vector editor, one segment at a time. The kernel never invents copper: it stores what is authored, shows it back, and validates it.

The routing loop an agent runs:

1. **Read state.** `GET /nets` (what must connect), `GET /copper` (what is already drawn), `GET /ratsnest` (remaining airwires — the unrouted pad-to-pad stubs), `GET /render/occupancy.ascii` (where there is room), and `GET /render/board.svg` / `board.png` (the picture).
2. **Draw.** `POST /copper/traces` (a path of points on a layer, a net, a width) and `POST /copper/vias` (a position, a drill size, the layers it connects).
3. **Validate.** Every op is DRC-checked internally on write (clearance, track width, via size); `GET /checks` reports it, and `POST /checks/run` invokes the KiCad oracle for the authoritative DRC.
4. **Repeat** until `route.unrouted_nets` is empty (except declared no-connects).

The old "route decisions in, copper out" seam is gone. The contract is now **"copper in, validation out."** Routing judgment lives in the agent (and, for a human, in the mouse hand); the kernel supplies the canvas, the ruler, and the red pen. There is no autorouter, no solver, no `POST /route`, and no Specctra DSN/SES interchange.

Net classes still matter: `audio` / `power` / `usb` carry layer preferences and default widths/clearances, which the DRC enforces. GND / power planes remain **pours** (zone geometry authored, filled later); they are not routed nets.

---

## 4. Document Schema

### 4.1 Project Document (top level)

```json
{
  "id": "proj_8f3a2c",
  "schema_version": 1,
  "name": "IMIX",
  "circuit": {
    "parts": [
      {
        "id": "U1",
        "part_type_id": "pt_opamp_tl074",
        "value": "TL074",
        "reference": "U1"
      }
    ],
    "pins": [
      { "id": "U1.1", "part_id": "U1", "pin_number": "1", "name": "OUT1" }
    ],
    "nets": [
      {
        "id": "net_audio_in_1",
        "name": "AUDIO_IN_1",
        "net_class": "audio",
        "pins": ["J1.2", "R1.1", "U1.3"]
      }
    ],
    "net_classes": [
      { "id": "audio", "layer_preference": ["F.Cu", "B.Cu"] },
      { "id": "power", "layer_preference": ["In1.Cu", "In2.Cu"] },
      { "id": "usb", "layer_preference": ["F.Cu"] }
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
      {
        "part_id": "U1",
        "position": { "x": 20.0, "y": 30.0 },
        "rotation": 0,
        "side": "F"
      }
    ],
    "copper": {
      "traces": [],
      "vias": [],
      "pours": []
    }
  },
  "fab": {
    "lcsc": [
      { "part_id": "U1", "lcsc_part": "C12345", "dnp": false, "rotation_offset": 0 }
    ]
  },
  "locks": {
    "owned_by": "agent:board-layout-v3",
    "regions": [
      { "owner": "human:arunoda", "bbox": [[0, 0], [20, 100]] }
    ],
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

### 4.2 Part Type (a file, not a menu item)

```json
{
  "id": "pt_opamp_tl074",
  "name": "TL074 quad op-amp",
  "manufacturer": "TI",
  "category": "amplifier",
  "symbol": {
    "pins": [
      { "number": "1", "name": "OUT1", "type": "output" },
      { "number": "2", "name": "IN1-", "type": "input" },
      { "number": "3", "name": "IN1+", "type": "input" },
      { "number": "4", "name": "V+", "type": "power_in" },
      { "number": "11", "name": "V-", "type": "power_in" }
    ]
  },
  "footprint_id": "fp_soic_14",
  "fab": {
    "lcsc": "C12345",
    "rotation_offset": 0,
    "dnp": false
  }
}
```

### 4.3 Footprint (geometry, kernel-validated)

```json
{
  "id": "fp_soic_14",
  "name": "SOIC-14",
  "units": "mm",
  "pads": [
    {
      "number": "1",
      "shape": "rect",
      "center": { "x": -3.81, "y": -2.667 },
      "size": { "w": 0.6, "h": 1.5 },
      "layers": ["F.Cu", "F.Mask", "F.Paste"]
    }
  ],
  "holes": [],
  "silk": { "lines": [], "arcs": [] },
  "courtyard": {
    "polygon": [[-4.5, -3.3], [4.5, -3.3], [4.5, 3.3], [-4.5, 3.3]]
  }
}
```

> The kernel validates footprint **geometry only** (pad/hole/silk/courtyard coherence, units, layer names). It does not verify electrical correctness — that's the oracle's job.

### 4.4 Checks Envelope (`GET /checks`)

```json
{
  "project_id": "proj_8f3a2c",
  "generated_at": "2026-08-14T07:29:00Z",
  "erc": {
    "status": "pass",
    "warnings": [
      { "code": "ERC_UNCONNECTED_PIN", "pin": "U1.5", "message": "unconnected input" }
    ],
    "errors": []
  },
  "drc": {
    "status": "fail",
    "errors": [
      {
        "code": "DRC_CLEARANCE",
        "a": "U1.1",
        "b": "R1.2",
        "distance_mm": 0.18,
        "min_clearance_mm": 0.2
      }
    ]
  },
  "route": {
    "status": "incomplete",
    "unrouted_nets": ["net_audio_in_2"],
    "airwires": 3,
    "vias": 12,
    "total_trace_mm": 402.1
  },
  "fab": {
    "status": "warn",
    "missing_lcsc": ["C2"],
    "dnp_parts": ["R9"],
    "rotation_fixture": "pass"
  }
}
```

### 4.5 Copper — traces and vias (the routing)

`board.copper` is what the agent draws. It is read via `GET /copper`, authored via `POST /copper/traces` and `POST /copper/vias`, and rendered via the board SVG/PNG/occupancy projections.

```json
{
  "copper": {
    "traces": [
      {
        "id": "tr_001",
        "net_id": "Net-(U1A--)",
        "layer": "F.Cu",
        "width_mm": 0.2,
        "points": [[20.0, 30.0], [25.0, 30.0], [25.0, 35.0]]
      }
    ],
    "vias": [
      {
        "id": "via_001",
        "net_id": "Net-(U1A--)",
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

A trace is a polyline on one copper layer, owned by one net. A via is a plated hole joining two or more copper layers, owned by one net. Pours (zone geometry + fill) are deferred (§8 row 7). Every trace/via is DRC-checked on write and appears in `GET /checks.drc` when it violates a rule.

---

## 5. API Surface

### 5.1 Conventions

- Base: `http://localhost:<port>/api/v1` (v1 is **local-only**).
- All bodies JSON; all responses JSON.
- Mutations append to `history` (op log).
- **No authentication in v1.** The web app and the API are trusted local processes. Do not implement login, API keys, JWT, CORS-as-auth, or `401/403`. `locks.owned_by` / history `author` strings are **labels** (`human:arunoda`, `agent:board-layout-v3`), not verified identities.
- Status codes we *do* use: `409` for lock conflicts; `422` for validation failure (with structured errors); `404` for unknown ids.
- When (if) this is ever hosted beyond localhost, auth is a new milestone — not a silent add-on to existing endpoints.

### 5.2 Endpoints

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
| `GET` | `/checks` | erc/drc/route/fab envelopes |
| `POST` | `/checks/run` | trigger oracle run (KiCad CLI) |
| `GET` | `/render/wiring.svg` | wiring SVG projection |
| `GET` | `/render/board.svg` | board SVG projection |
| `GET` | `/render/board.png` | board PNG projection |
| `GET` | `/render/occupancy.ascii` | occupancy ASCII projection |
| `GET` | `/export/kicad` | `.kicad_pcb` (interchange) |
| `GET` | `/export/gerber` | Gerber RS-274X + Excellon drill |
| `GET` | `/export/bom` | BOM CSV (JLCPCB columns) |
| `GET` | `/export/cpl` | CPL CSV (JLCPCB rotation offsets) |
| `POST` | `/locks` | acquire/release locks |
| `GET` | `/locks` | list active locks |

### 5.3 Mutation semantics

Every mutation is an **op** in the log:

```json
{
  "type": "place_part",
  "part_id": "U1",
  "position": { "x": 20.0, "y": 30.0 },
  "rotation": 0,
  "side": "F"
}
```

Routing is authored as ordinary ops too:

```json
{
  "type": "add_trace",
  "id": "tr_001",
  "net_id": "net_audio_in_1",
  "layer": "F.Cu",
  "width_mm": 0.2,
  "points": [[20.0, 30.0], [25.0, 30.0], [25.0, 35.0]]
}
```

```json
{
  "type": "add_via",
  "id": "via_001",
  "net_id": "net_audio_in_1",
  "position": { "x": 25.0, "y": 35.0 },
  "size_mm": 0.6,
  "drill_mm": 0.3,
  "layers": ["F.Cu", "B.Cu"]
}
```

- Ops are **append-only** and idempotent by `op_id` (agents retry safely).
- Locks prevent concurrent human+agent edit wars; `409` on conflict, not silent last-write-wins.

---

## 6. Validation Strategy

### 6.1 Two-tier checks

```
┌──────────────────────────────────────────────────────────────┐
│  Tier 1: INTERNAL (fast, always on, runs on every op)        │
│  · schema conformance        · footprint geometry validity    │
│  · net class sanity          · pin/part reference integrity   │
│  · ERC (wiring)              · placement bounds              │
│  · trace/via clearance       · track width / via size rules   │
│  · connectivity (airwire count / ratsnest)                   │
└──────────────────────────────────────────────────────────────┘
                            │
                            ▼
┌──────────────────────────────────────────────────────────────┐
│  Tier 2: ORACLE (authoritative, on demand, slower)           │
│  · kicad-cli sch erc --format json                            │
│  · kicad-cli pcb drc --format json                            │
│  · runs in Docker, pinned KiCad version                      │
│  · results merged into GET /checks                            │
└──────────────────────────────────────────────────────────────┘
```

- **Internal checks** catch most issues cheaply and give fast feedback.
- **KiCad CLI** is the trusted oracle — when internal and oracle disagree, **the oracle wins**.
- Pin the KiCad version in CI; KiCad runs in Docker for reproducibility.
- **Golden boards** measure parity (see §10). **IMIX is the first real board** we must be able to design end-to-end; we only trust an exporter when its output matches that board's production files. Later golden boards reuse the same harness.

### 6.2 JLCPCB as a rules + format test suite

JLCPCB is treated as **manufacturing reality**, encoded as tests:

- **BOM columns** — exact column set/order JLCPCB expects.
- **CPL rotation** — per-part rotation-offset fixtures (each part type declares `rotation_offset`, verified against a fixture board).
- **File format** — Gerber + drill output diffed against known-good files.

---

## 7. Hard vs. Easy (Frontier-Model-Aware)

| Tier | Items | Why |
|------|-------|-----|
| **EASY** | REST/JSON store · SVG views · BOM CSV · wiring ERC · package generators | Well-trodden, deterministic, testable |
| **MEDIUM** | Gerber RS-274X + Excellon drill · CPL rotation offsets | Spec-heavy but stable, fixtures exist |
| **HARD** | Copper pours · trusted DRC · routing geometry (clearance/width/connectivity) · fab folklore · datasheet-correct footprints · concurrent human+agent merging (op log + locks) | Requires judgment, accumulated domain knowledge, and concurrency discipline |

**Frontier-model awareness:** the "easy" tier is the kind of thing models already do well — deterministic, well-documented, self-testable. The "hard" tier is where domain folklore and judgment live, and where a dumb-kernel + oracle strategy pays off: we let KiCad carry the hard DRC knowledge and we encode only the seams — routing itself is authored by the agent, not solved in-kernel.

---

## 8. Build Order

Kernel capabilities grow in this order. **Product acceptance is not "the API exists"** — it is **Milestone 1: design IMIX end-to-end** (§11). Each row below is a capability the IMIX document needs; IMIX is the fixture that proves the row.

| # | Capability | What IMIX forces us to prove |
|---|------------|------------------------------|
| 1 | **Doc + HTTP + ERC + wiring SVG** | 58 placed parts, 33 electrical nets, pin/part integrity, wiring projection of the 4-channel mixer graph |
| 2 | **Footprints + preview + place + board SVG** | 7 footprint types (0402 R/C, 1206 C, SOIC-8-1EP, RV09 pot, 1x05 socket, Power_Connector), dual-side place (54 top / 4 bottom), 30.48 × 68.58 mm outline |
| 3 | **BOM + CPL with rotation fixture suite** | Match `production/bom.csv` columns and grouping; match `production/positions.csv` Mid X/Y/Rotation/Layer (incl. KiCad↔CPL Y-sign and rotation-offset folklore) |
| 4 | **Trace/via model + pad DRC + rats** | 311 segments, 34 vias, Default netclass 0.2 mm track / 0.2 mm clearance / 0.6 mm via / 0.3 mm drill |
| 5 | **Gerber + drill of pads/traces** | Diff against `production/imix.zip` (4-layer RS-274X + PTH/NPTH Excellon) |
| 6 | **Agent-driven routing loop** | Author IMIX copper (311 segments, 34 vias) via `POST /copper/traces` + `POST /copper/vias` from the authored netlist + placements; copper must pass the oracle DRC and Gerber parity (or a recorded known gap) |
| 7 | **Pours (last, or never in v1)** | IMIX uses inner-layer `GND` (In1.Cu) and `V_SUPPLY` (In2.Cu) zones. Milestone 1 may treat pours as a **known gap** if the reference Gerbers are accepted as the pour oracle; a pour engine is still not a v1 kernel feature |

After Milestone 1, the same capability ladder is re-run against 8bit, then 4mix, then 16bit, then 32bit (§10.7).

---

## 9. Design Principles

1. **One API, two clients.** Humans and agents share the exact same REST surface. Divergence is a bug.
2. **Checks are the eyes.** Structured check envelopes replace vision for agents. `GET /checks`, `GET /copper`, `GET /ratsnest`, `GET /parts`, `GET /nets` are how an agent "sees" the board.
3. **Locks over undo-wars.** Append-only op log + locks, not last-write-wins merging.
4. **Recipes over genius.** Shipped parts are samples; geometry is validated, never invented. No datasheet parser in-kernel.
5. **Fab files are tests.** JLCPCB BOM/CPL/Gerber output is verified as a test suite, not an afterthought.
6. **Dependencies are adapters.** KiCad and JLCPCB live behind replaceable seams; routing has no seam because the agent does it directly.
7. **Every geometry exporter is guilty until a golden board matches.** No exporter ships without golden-board parity.

---

## 10. Golden Boards

We validate all geometry exporters and fab outputs against the **Bread Modular KiCad projects**.

- **Upstream repo:** https://github.com/bread-modular/bread-modular
- **In-tree reference copy:** `golden/bread-modular/` (file snapshot of the upstream tree, not a nested git checkout of that repo)
- **Libraries:** `golden/bread-modular/opt/` — in-repo `.pretty` dirs plus the four git submodules from `golden/bread-modular/.gitmodules` (initialized locally; see §10.1.1)
- **IMIX path:** `golden/bread-modular/modules/imix/` (module version **2.0.0**)

IMIX is **initial validator / golden board #1**. Nothing in the kernel is "done" until an agent (or `curl`) can author IMIX as a typed document and the exporters match the IMIX production set. Later boards only add complexity; they do not replace IMIX.

### 10.1 What IMIX actually is

A 4-channel analog mixer (inverting buffers into a summing amp + Vmid bias) on a standard Bread Modular tile. No MCU, no USB, no crystal, no RF. That is why it is first: it stresses the document, footprints, dual-side THT pots, 4-layer stackup, audio/power nets, and fab exporters — without digital-domain folklore.

| Fact | Value (from the reference files) |
|------|----------------------------------|
| KiCad | pcbnew **9.0** (`imix.kicad_pcb` version `20241229`); production Gerbers stamped **KiCad 9.0.3** (2025-10-11) |
| Outline | rectangle **30.48 × 68.58 mm** (`Edge.Cuts` from `(46.99, 40.64)` to `(77.47, 109.22)`) |
| Stackup | **4 layers** `F.Cu` / `In1.Cu` / `In2.Cu` / `B.Cu`, 1.6 mm FR4, 1 oz (0.035 mm) copper |
| Placed parts | **58** (54 top, 4 bottom). Simulation sources `V1`–`V4` in the schematic are **not** on the board / BOM |
| Unique footprints | **7** (see §10.2) |
| Nets | **33** electrical nets + net 0 (no-connect / unused zone net) |
| Copper | **311** track segments, **34** vias, **6** zones (authoritative pours: `GND` on `In1.Cu`, `V_SUPPLY` on `In2.Cu`) |
| Default netclass | clearance **0.2 mm**, track **0.2 mm**, via **0.6 / 0.3 mm** |
| Production | `production/bom.csv`, `production/positions.csv` (CPL), `production/designators.csv`, `production/netlist.ipc`, `production/imix.zip` (Gerber + drill) |

Reference files (do not invent a second source of truth):

```
golden/bread-modular/modules/imix/
  imix.kicad_sch          schematic (single sheet)
  imix.kicad_pcb          board + embedded footprints
  imix.kicad_pro          netclass / DRC defaults
  production/bom.csv      JLCPCB-style grouped BOM
  production/positions.csv
  production/designators.csv
  production/netlist.ipc  IPC-D-356
  production/imix.zip     Gerbers + Excellon
```

There are **no standalone `.kicad_mod` files** in the IMIX module. Footprint geometry lives **embedded in `imix.kicad_pcb`**. After initializing `opt/` (submodules + in-repo libs), the custom libraries resolve as follows.

### 10.1.1 `opt/` libraries after submodule init

`golden/bread-modular/.gitmodules` lists four submodules. They were empty in the shallow snapshot; they are now checked out under `golden/bread-modular/opt/`, and the in-repo (non-submodule) `opt/` trees were copied from upstream `main`.

| Path | Kind | What it actually contains |
|------|------|---------------------------|
| `opt/KiCadLibraries` | submodule `arunoda/KiCadLibraries` | `benjiaomodular.pretty` — includes `Potentiometer_RV09.kicad_mod` (and NoBracket / panel-hole variants) |
| `opt/Type-C.pretty` | submodule `arunoda/Type-C.pretty` | `HRO-TYPE-C-31-M-12.kicad_mod` (boards call this `BreadModular_TypeC`) |
| `opt/AudioJacks` | submodule `clacktronics/AudioJacks` | 3.5 mm jack footprints (not used by IMIX) |
| `opt/Panelization.pretty` | submodule `madworm/Panelization.pretty` | mouse-bite slots |
| `opt/BreadModular_MISC.pretty` | **in-repo** (not a submodule) | `Power_Connector`, `K2-1808SN-A4SW-01`, `SOIC-8 Generic`, … |
| `opt/BreadModular_DC.pretty` | in-repo | `DC-182-25A` |
| `opt/Breakouts/RP2350A/RP2350_60QFN_minimal.pretty` | in-repo | RP2350 QFN-60 + `L_pol_2016` (16bit) |

**Still missing as a named library:** `BreadModular_Pots`. Every golden board references `BreadModular_Pots:Potentiometer_RV09` (30 placements across IMIX / 8bit / 4mix / 16bit / 32bit), but **no `BreadModular_Pots.pretty` exists** in upstream `opt/` or in any submodule. The same filename lives at:

```
opt/KiCadLibraries/benjiaomodular.pretty/Potentiometer_RV09.kicad_mod
```

Treat that file as the stand-alone source for `fp_rv09`. KiCad nickname `BreadModular_Pots` was a local fp-lib-table alias that was never committed. Milestone 1 still authors footprint JSON from the **embedded PCB geometry** in `imix.kicad_pcb` (authoritative for pad/hole coordinates); the `.kicad_mod` is the human-readable cross-check, not a second source of truth.

Other custom nicknames that *do* resolve after init: `BreadModular_MISC` → `opt/BreadModular_MISC.pretty`, `BreadModular_TypeC` → `opt/Type-C.pretty`.

### 10.2 IMIX part types and footprints (the document must contain all of these)

Every row is one `POST /part-types` + one `POST /footprints` (shared footprints are posted once). Shipped samples may coincidentally look like these; they are **not** an allowed-set. An agent designing IMIX authors them.

#### Footprint JSON that must exist

| `footprint_id` | KiCad lib:name | Kind | Used by | Geometry the kernel must accept |
|----------------|----------------|------|---------|----------------------------------|
| `fp_r_0402` | `Resistor_SMD:R_0402_1005Metric` | 2-pad SMD | R1–R29 | 0402 metric pads + courtyard |
| `fp_c_0402` | `Capacitor_SMD:C_0402_1005Metric` | 2-pad SMD | C1–C15, C17, C18 | 0402 metric pads + courtyard |
| `fp_c_1206` | `Capacitor_SMD:C_1206_3216Metric` | 2-pad SMD | C16 | 1206 metric pads + courtyard |
| `fp_soic8_ep` | `Package_SO:SOIC-8-1EP_3.9x4.9mm_P1.27mm_EP2.29x3mm` | 8 signal + EP | U1, U2, U3 | pads 1–8 + **pad 9** exposed paddle (SMD rect). Pad 9 is not in the schematic symbol; treat as mechanical / DNP-net or same net as thermal pad practice, but the **footprint JSON must include it** or courtyard/Gerber parity fails |
| `fp_rv09` | `BreadModular_Pots:Potentiometer_RV09` (alias; file is `opt/KiCadLibraries/benjiaomodular.pretty/Potentiometer_RV09.kicad_mod`) | 3-pin THT + mounting | RV1–RV4 | pads 1/2/3 thru-hole + unnumbered mounting holes; **bottom side** |
| `fp_socket_1x05` | `Connector_PinSocket_2.54mm:PinSocket_1x05_P2.54mm_Vertical` | 5-pin THT | INPUT1, OUTPUT1 | 2.54 mm pitch, pin 1 rect / 2–5 oval |
| `fp_power_conn` | `BreadModular_MISC:Power_Connector` | 5-pin THT | GND1, V_SUPPLY1 | same 1x05 pitch family; all five pads of each connector are commoned (GND or V_SUPPLY) |

#### Part-type JSON that must exist (one type per value + footprint)

| `part_type_id` | Value | Footprint | Designators | Qty | Symbol pins |
|----------------|-------|-----------|-------------|-----|-------------|
| `pt_r_1m_0402` | 1M | `fp_r_0402` | R1–R4 | 4 | 1, 2 passive |
| `pt_r_22k_0402` | 22k | `fp_r_0402` | R5–R12, R17–R20, R25 | 13 | 1, 2 |
| `pt_r_100_0402` | 100 | `fp_r_0402` | R13–R16, R21–R24 | 8 | 1, 2 |
| `pt_r_1k_0402` | 1k | `fp_r_0402` | R26 | 1 | 1, 2 |
| `pt_r_10k_0402` | 10k | `fp_r_0402` | R27, R28 | 2 | 1, 2 |
| `pt_r_10_0402` | 10 | `fp_r_0402` | R29 | 1 | 1, 2 |
| `pt_c_100pf_0402` | 100pf | `fp_c_0402` | C1–C4, C13 | 5 | 1, 2 |
| `pt_c_0u1_0402` | 0.1uf | `fp_c_0402` | C7, C10–C12, C14, C15, C17, C18 | 8 | 1, 2 |
| `pt_c_10uf_0402` | 10uf | `fp_c_0402` | C5, C6, C8, C9 | 4 | 1, 2 |
| `pt_c_100uf_1206` | 100uf | `fp_c_1206` | C16 | 1 | 1, 2 |
| `pt_pot_50k_rv09` | 50k | `fp_rv09` | RV1–RV4 | 4 | 1, 2, 3 |
| `pt_mcp6002_soic8` | MCP6002-xSN | `fp_soic8_ep` | U1, U2, U3 | 3 | dual op-amp: 1 OUTA, 2 INA−, 3 INA+, 4 V−/GND, 5 INB+, 6 INB−, 7 OUTB, 8 V+ |
| `pt_conn_socket_1x05` | Conn_01x05_Socket | `fp_socket_1x05` | INPUT1, OUTPUT1 | 2 | 1–5 |
| `pt_conn_power_1x05` | Conn_01x05_Pin | `fp_power_conn` | GND1, V_SUPPLY1 | 2 | 1–5 |

`fab.lcsc` on these part types may be empty: the reference `production/bom.csv` **LCSC Part # column is blank for every row**. Milestone 1 BOM parity is **columns + grouping + designators + footprint short-name + value + quantity**, not invented LCSC numbers. When we later fill LCSC, that is a fab-layer edit, not a reason to fail IMIX golden.

Do **not** put schematic-only SPICE sources (`V1` VDC, `V2`–`V4` VSIN) or power-flag symbols (`#PWRxx`, `GND`, `+5V`) in `circuit.parts`. They are not in the BOM or CPL.

### 10.3 IMIX netlist the document must contain

Named nets (global labels in `imix.kicad_sch`) plus KiCad auto-names from the PCB. Connectivity below is taken from pad-net assignment in `imix.kicad_pcb` and is the Milestone 1 netlist fixture.

**Power / bias**

| Net | Class | Pins (non-exhaustive role) |
|-----|-------|------------------------------|
| `GND` | `power` | U1.4, U2.4, U3.4; C5–C12.2, C14.2, C15.2, C16.2, C17.2, C18.2; R28.2; GND1.1–5 |
| `V_SUPPLY` | `power` | U1.8, U2.8, U3.8; C14.1, C17.1, C18.1; R27.1; V_SUPPLY1.1–5. **Inner pour on In2.Cu** |
| `V_MID` | `power` | U3.3; R21.2, R22.2, R23.2, R24.2, R29.2 (common mid-rail) |
| `V_MID_1` | `power` | U2.3, C5.1, C7.1, R4.1, R21.1, RV1.1 |
| `V_MID_2` | `power` | U2.5, C6.1, C10.1, R3.1, R22.1, RV2.1 |
| `V_MID_3` | `power` | U1.3, C9.1, C12.1, R1.1, R24.1, RV3.1 |
| `V_MID_4` | `power` | U1.5, C8.1, C11.1, R2.1, R23.1, RV4.1 |

**I/O**

| Net | Class | Pins |
|-----|-------|------|
| `IN_1` | `audio` | INPUT1.1, R4.2, R8.1 |
| `IN_2` | `audio` | INPUT1.2, R3.2, R7.1 |
| `IN_3` | `audio` | INPUT1.3, R1.2, R6.1 |
| `IN_4` | `audio` | INPUT1.4, R2.2, R5.1 |
| `MIXOUT` | `audio` | OUTPUT1.1–5, R26.2 |
| `unconnected-(INPUT1-Pin_5-Pad5)` | (no-connect) | INPUT1.5 only — ERC may warn; must not be tied to another net |

**Per-channel inverting buffers (U1/U2) and summer (U3)** — keep the KiCad auto-names so oracle net names match:

| Net | Role |
|-----|------|
| `Net-(U1A--)` | U1A inverting node (U1.2, R6.2, R9.1, C1.1) |
| `Net-(C1-Pad2)` | U1A output / feedback (U1.1, C1.2, R9.2, R13.1) |
| `Net-(U1B--)` | U1B inverting node (U1.6, R5.2, R10.1, C2.1) |
| `Net-(C2-Pad2)` | U1B output / feedback (U1.7, C2.2, R10.2, R14.1) |
| `Net-(U2A--)` | U2A inverting node (U2.2, R8.2, R11.1, C3.1) |
| `Net-(C3-Pad2)` | U2A output / feedback (U2.1, C3.2, R11.2, R15.1) |
| `Net-(U2B--)` | U2B inverting node (U2.6, R7.2, R12.1, C4.1) |
| `Net-(C4-Pad2)` | U2B output / feedback (U2.7, C4.2, R12.2, R16.1) |
| `Net-(R13-Pad2)` | RV3 wiper chain (R13.2, RV3.3) |
| `Net-(R14-Pad2)` | RV4 wiper chain (R14.2, RV4.3) |
| `Net-(R15-Pad2)` | RV1 wiper chain (R15.2, RV1.3) |
| `Net-(R16-Pad2)` | RV2 wiper chain (R16.2, RV2.3) |
| `Net-(R17-Pad1)` | RV3 pot (R17.1, RV3.2) |
| `Net-(R18-Pad1)` | RV4 pot (R18.1, RV4.2) |
| `Net-(R19-Pad1)` | RV1 pot (R19.1, RV1.2) |
| `Net-(R20-Pad1)` | RV2 pot (R20.1, RV2.2) |
| `Net-(U3A--)` | summer inverting node (U3.2, R17.2, R18.2, R19.2, R20.2, R25.1, C13.1) |
| `Net-(C13-Pad2)` | summer output (U3.1, C13.2, R25.2, R26.1) |
| `Net-(U3B-+)` | U3B + / Vmid divider (U3.5, R27.2, R28.1, C15.1, C16.1) |
| `Net-(U3B--)` | U3B unity feedback (U3.6, U3.7, R29.1) |

`GET /nets` must list every net above with the pin set. Channel topology (four inverting buffers → four pots → U3A summer, U3B mid-rail buffer) is what internal ERC is scoring.

### 10.4 Board outline, stackup, placements

`POST /board/outline` for IMIX:

```json
{
  "units": "mm",
  "polygon": [[46.99, 40.64], [77.47, 40.64], [77.47, 109.22], [46.99, 109.22]],
  "stackup": {
    "layers": ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"],
    "copper_weight_oz": 1,
    "board_thickness_mm": 1.6
  }
}
```

`POST /placements` must include all 58 rows. **CPL (`production/positions.csv`) is the fab-layer fixture**; PCB `(at x y rot)` is the board-layer fixture. They are **not identical**:

- CPL Y is negated relative to KiCad Y (Fabrication Toolkit / JLCPCB convention).
- Several rotations differ (U1/U2/U3: PCB `180°` vs CPL `90°`; RV1–RV4: PCB `180°` on `B.Cu` vs CPL `0°` on `bottom`; INPUT1 / V_SUPPLY1 / GND1 X/Y also shift). Those deltas **are** the rotation-offset + exporter-convention fixtures — do not "fix" the reference.

Author `board.placements` from the PCB (kernel coordinates). Author `fab` rotation offsets so `GET /export/cpl` matches `positions.csv` exactly.

CPL excerpt (complete file is the fixture; 58 data rows):

| Designator | Mid X | Mid Y | Rotation | Layer |
|------------|-------|-------|----------|-------|
| U1 | 70.039 | -79.3108 | 90.0 | top |
| U2 | 54.3306 | -79.3354 | 90.0 | top |
| U3 | 62.5602 | -57.1642 | 90.0 | top |
| RV1 | 69.977 | -66.89 | 0.0 | bottom |
| RV2 | 54.737 | -66.89 | 0.0 | bottom |
| RV3 | 69.977 | -95.592 | 0.0 | bottom |
| RV4 | 54.737 | -95.592 | 0.0 | bottom |
| INPUT1 | 73.66 | -50.8 | 0.0 | top |
| OUTPUT1 | 50.8 | -50.8 | 0.0 | top |
| V_SUPPLY1 | 63.5 | -50.8 | 90.0 | top |
| GND1 | 63.5 | -96.52 | 90.0 | top |

### 10.5 Checks that must pass for IMIX

`GET /checks` after `POST /checks/run` (oracle invoked):

| Envelope | Milestone 1 bar |
|----------|-----------------|
| `erc` | No errors on the 58-part netlist. Allowed: warning on `INPUT1.5` no-connect; ignore schematic-only SPICE / power-flag unused pins. Pin-type conflicts (power vs passive on connector pins) must match the **reference schematic's** oracle result, not an invented stricter policy |
| `drc` | `kicad-cli pcb drc --format json` on `GET /export/kicad` has the **same error/warning codes** as the same command on `imix.kicad_pcb`. Default netclass 0.2 mm clearance is the floor |
| `route` | 0 unexpected airwires on the 33 nets after copper is authored. `unconnected-(INPUT1-Pin_5-Pad5)` is allowed to remain open |
| `fab` | BOM grouping matches `production/bom.csv`; every CPL row present; rotation-offset fixture **pass**; LCSC may be empty |

Internal (Tier 1) checks that must be green before the oracle is even called:

- schema + part/pin reference integrity for all 58 parts
- every footprint geometry valid (pads/holes/courtyard, including SOIC EP pad 9 and RV09 mounting holes)
- every placement inside the 30.48 × 68.58 mm outline
- net class sanity (`audio` vs `power`)
- courtyard overlap / pad-on-pad internal DRC for the 0402 field

### 10.6 KiCad validation harness (how we run IMIX)

This is the plan for the harness — not an implementation in this change.

1. **Pin KiCad in Docker** to the version that produced the golden Gerbers: **9.0.3** (see `imix-Edge_Cuts.gm1` header `GenerationSoftware,KiCad,Pcbnew,9.0.3`). Later boards may need 10.x (32bit pcb is generator_version `10.0`); the harness must be multi-version.
2. **Reference oracle snapshot.** Once, run:
   - `kicad-cli sch erc --format json golden/bread-modular/modules/imix/imix.kicad_sch`
   - `kicad-cli pcb drc --format json golden/bread-modular/modules/imix/imix.kicad_pcb`
   - Store the JSON next to the fixture as the expected envelope. Subsequent runs compare structurally (code + severity + object refs), not byte-for-byte timestamps.
3. **Candidate path.** Author IMIX via the HTTP API → `GET /export/kicad` → same two `kicad-cli` commands in the same Docker image → diff against the snapshot.
4. **Gerber path.** `GET /export/gerber` vs unzip of `production/imix.zip`. Compare by layer function, not zip member mtime.
5. **BOM / CPL path.** `GET /export/bom` vs `production/bom.csv`; `GET /export/cpl` vs `production/positions.csv`.
6. **IPC (optional for Milestone 1).** `production/netlist.ipc` is a secondary netlist/via fixture. Not a ship-blocker if Gerber + DRC + BOM/CPL pass; record as a known gap if skipped.

Required members of `production/imix.zip`:

| File | Function |
|------|----------|
| `imix-F_Cu.gtl` | front copper |
| `imix-In1_Cu.g1` | inner 1 (GND pour lives here) |
| `imix-In2_Cu.g2` | inner 2 (V_SUPPLY pour lives here) |
| `imix-B_Cu.gbl` | back copper |
| `imix-F_Mask.gts` / `imix-B_Mask.gbs` | solder mask |
| `imix-F_Paste.gtp` / `imix-B_Paste.gbp` | paste (bottom paste is tiny — pots are THT) |
| `imix-F_Silkscreen.gto` / `imix-B_Silkscreen.gbo` | silk |
| `imix-Edge_Cuts.gm1` | profile 30.48 × 68.58 mm |
| `imix-PTH.drl` / `imix-NPTH.drl` | Excellon |
| `imix-PTH-drl_map.gbr` / `imix-NPTH-drl_map.gbr` | drill maps (optional to emit; must not break the zip contract if we claim "same files") |

**Parity rule for copper pours:** inner Gerbers are pour-dominated. Until a pour engine exists, Milestone 1 may either (a) import reference zone fills into `board.copper.pours` as opaque geometry the Gerber exporter dumps, or (b) mark In1/In2 Gerber byte-diff as a **known gap** while still requiring F.Cu / B.Cu / Edge.Cuts / drill / mask / paste parity. (a) is preferred — it does not require writing a pour engine.

### 10.7 Roadmap after IMIX

Same tile outline (30.48 × 68.58 mm) unless noted. Each board is a new golden fixture, not a rewrite of the kernel.

| # | Board | Version / path | Why it is next | What it adds on top of IMIX |
|---|-------|----------------|----------------|------------------------------|
| 1 | **IMIX** | 2.0.0 `modules/imix` | Analog-only, 4-layer, production complete | 58 parts, 7 footprints, 33 nets, dual-side THT pots, inner GND/V_SUPPLY pours. **Milestone 1** |
| 2 | **8bit** | 1.2.1 `modules/8bit` | Smallest digital step | **Fewer parts (24 / 23 CPL)** but first **MCU**: ATtiny1616-M in **VQFN-20-EP** (0.4 mm pitch). 2-layer only. LED 0603, mode **pushbutton**, 3× RV09, UART/MIDI (`MIDI`, `TX`, `UDPI`), CV + gate (`CV1`/`CV2`/`BUFF_CV*`/`GATE_OUT`/`AUDIO_OUT`). Firmware in-tree (drums / lfo / supersaw / helloworld) is **out of scope** for the PCB tool — only the board document |
| 3 | **4mix** | 1.0.2 `modules/4mix` | Analog scale-up | **~167 parts**, 115 nets, **91.44 × 68.58 mm** (3 tiles wide). Hierarchical schematic (`channel_1`–`4`, `overdrive`, `sends`). 11× MCP6002, **17 pots**, 4× SMA diodes (SS14/SS210), 1x08 sockets, **dual** power connectors (GND1/2, V_SUPPLY1/2), send/return + overdrive nets. 4-layer, audio-leakage-sensitive routing. First test of document size + hierarchical schematics |
| 4 | **16bit** | 1.6.0 `modules/16bit` | First modern MCU + USB + memory | **RP2350 QFN-60** with thermal vias (in-module `RP2350_60QFN_minimal.pretty`), **USB-C** (`HRO-TYPE-C-31-M-12`), 12 MHz crystal, inductor `L_pol_2016`, W25Q128 flash, PSRAM, **PT8211 I2S DAC**, MCP6002 analog front-end. 2-layer, 58 parts, 68 nets including `USB_D+`/`USB_D-`, `+1V1`/`+3V3`, QSPI, I2S (`BCK`/`DIN`/`WS`). Fine-pitch + USB netclass + crystal load caps |
| 5 | **32bit** | 1.0.0 `modules/32bit` | RF module + codec + 4-layer digital | **ESP32-S3-WROOM-1U-N16R8** module, **ES8388** (U4 QFN-28, value blank `~` in BOM), USB-C, ferrite bead, 6× 100 µF, split rails `+3V3` / `+3V3_ESP32` / `+3V3_8388`, I2S (`MCLK`/`SCLK`/`LRCK`/`DSDIN`/`ASDOUT`). 4-layer, 62 parts, 74 nets, many intentional unconnected ESP32 IO. Antenna keepout + module courtyard + codec analog/digital split |

16bit+ (`modules/16bit+`) is **not** a golden board in this plan.

### 10.8 How a new golden board is added

1. Confirm the module under `golden/bread-modular/modules/<name>/` has `*.kicad_sch`, `*.kicad_pcb`, and `production/{bom,positions,*.zip}`.
2. Inventory parts, footprints, nets, outline (same method as §10.1–§10.4) into this document.
3. Author the equivalent document via the HTTP API (never by pasting `.kicad_pcb` into the store).
4. Run the harness (§10.6). Export and diff against that module's production files.
5. Record remaining deltas as **known gaps** on that board's milestone row.

---

## 11. Milestone 1 — Design IMIX end-to-end with our tool

**Status:** plan only. Do not treat any kernel/exporter as complete until this section is checkable and green.

**One-line DoD:** an agent, using only the HTTP JSON API (no privileged UI, no hand-edited KiCad), authors the IMIX board document and the exporters match the IMIX reference.

### 11.1 In scope

- Author IMIX `circuit` / `board` / `fab` via `POST /projects`, `POST /part-types`, `POST /footprints`, `POST /projects/:id/ops`, `POST /placements`, `POST /board/outline`, `POST /nets/:id/class`. Local, **no auth**.
- All 14 part types, 7 footprints, 58 parts, 33 nets, outline/stackup, and 58 placements from §10.
- Internal ERC + `GET /checks` + Dockerized KiCad 9.0.3 oracle on the exported `.kicad_pcb`.
- `GET /export/kicad`, `GET /export/gerber`, `GET /export/bom`, `GET /export/cpl`.
- Wiring SVG / board SVG / occupancy ASCII must be generable (projections — not a parity target).

### 11.2 Out of scope (explicitly not required to close Milestone 1)

- A pour engine (import reference zone geometry or accept the In1/In2 known gap — §10.6).
- An autorouter producing a *better* IMIX than the reference (matching the reference copper is enough).
- LCSC numbers, datasheet parsing, chat, MCP, a brain.
- 8bit / 4mix / 16bit / 32bit (those are later golden-board milestones).
- Firmware, front-panel art beyond what the PCB silk already encodes.

### 11.3 Definition of done (checkable)

A reviewer can tick these without opening a GUI:

1. **Document completeness**
   - [ ] `GET /projects/:id` contains exactly the 58 BOM/CPL designators in `circuit.parts` (no extras, no missing).
   - [ ] Every part has a `part_type_id` whose `symbol.pins` cover every pad used on a net (SOIC pad 9 may be unnetted).
   - [ ] `GET /footprints/:id` for all 7 IMIX footprints returns kernel-valid geometry.
   - [ ] `GET /nets` returns the 33 nets in §10.3 with the same pin membership (order irrelevant).
   - [ ] `GET /board/outline` equals the 30.48 × 68.58 mm rectangle and 4-layer 1.6 mm stackup.
   - [ ] `GET /parts` placements match `imix.kicad_pcb` `(at x y rot)` / side within **0.01 mm / 0.1°**.
2. **Checks**
   - [ ] `GET /checks` `erc.status` is `pass` or `warn` with only the allow-listed warnings in §10.5.
   - [ ] `POST /checks/run` oracle DRC JSON matches the stored IMIX reference oracle snapshot (same error codes).
   - [ ] `route.unrouted_nets` is empty except the INPUT1.5 no-connect.
   - [ ] `fab.rotation_fixture` is `pass`; `fab.missing_lcsc` may list every part (reference LCSC is empty).
3. **Export parity**
   - [ ] `GET /export/kicad` is loadable by pinned KiCad 9.0.3.
   - [ ] `GET /export/bom` matches `golden/bread-modular/modules/imix/production/bom.csv` on columns `Designator,Footprint,Quantity,Value` (grouped designator sets equal; LCSC column may both be empty). Footprint short names match the reference (`0402`, `1206`, `SOIC-8-1EP_…`, `Potentiometer_RV09`, `PinSocket_1x05_P2.54mm_Vertical`, `Power_Connector`).
   - [ ] `GET /export/cpl` matches `production/positions.csv` on Designator, Mid X, Mid Y, Rotation, Layer — **numeric tolerance 0.01 mm / 0.1°**, layer names `top`/`bottom`.
   - [ ] `GET /export/gerber` vs `production/imix.zip`: Edge.Cuts, F.Cu, B.Cu, F/B Mask, F/B Paste, PTH.drl, NPTH.drl match (layer-function diff or agreed Gerber-compare tool). In1.Cu / In2.Cu match **or** are listed as the pour known gap.
4. **API-only authorship**
   - [ ] A recorded `history` op log (or a script of `curl` calls) recreates the document from an empty project. Replaying it is idempotent.
   - [ ] No step required opening the p5 client. If the UI can show IMIX, `curl` already could.

### 11.4 Known gaps we are allowed to carry out of Milestone 1

Record them in the review, do not silently expand scope:

| Gap | Why allowed |
|-----|-------------|
| Inner-layer pour fills | No pour engine in v1; import or skip In1/In2 byte-diff |
| Silk / Fab text glyph outlines | Cosmetic unless it changes courtyard or paste |
| IPC-D-356 `netlist.ipc` | Secondary; Gerber + DRC + BOM/CPL are the bar |
| LCSC column empty | Matches the reference |
| SPICE sources not in the document | Not fabricated |
| Exact KiCad UUID / timestamp / `(generator_version)` fields | Not geometry |

Anything else that differs from the IMIX production set is a **failed** Milestone 1.

---

## 12. Explicit Non-Goals (v1)

- ❌ An autorouter (routing is authored by the agent via copper ops, validated by DRC)
- ❌ A pour engine (deferred to last, or never in v1)
- ❌ A datasheet parser
- ❌ A "brain" / in-kernel AI model
- ❌ Chat or MCP interface
- ❌ Authentication / multi-tenant hosting (v1 is localhost, no `401/403`)
- ❌ Closing 8bit / 4mix / 16bit / 32bit before IMIX is green
