# DESIGN.md — PCB Design Tool for the AI-Agent Era

> **Status:** Agreed spec. This document is the single source of truth for the product.
> **Audience:** human contributors, AI agents, and the next engineer who will extend the golden-board milestone plan.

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
   - `intent` — what the board is for, human/agent notes, design goals
   - `circuit` — parts, pins, nets (the logical schematic graph)
   - `board` — outline, stackup, placements, copper (the physical realization)
   - `fab` — LCSC part numbers, DNP flags, rotation offsets (manufacturing reality)
   - `locks` — concurrency control (who owns which regions)
   - `history` — append-only operation log, git-friendly

2. **Parts are files, not a menu.** A part type is JSON with `symbol` (pins), `footprint` (pads/holes/silk/courtyard), and `fab` (lcsc, rotation_offset, dnp). Agents author parts via `POST /part-types` and `POST /footprints`. The kernel **validates geometry only** — it never invents parts. Shipped parts are **samples, not an allowed set**. Datasheet parsing is **not** a kernel feature.

3. **Views are projections, never stored.** Wiring SVG, board SVG/PNG, occupancy ASCII are all derived on the fly. The p5/canvas browser client sends the **same HTTP ops** as agents. There is no separate "UI state" that diverges from the document.

4. **Checks are the eyes.** `GET /checks` returns structured `erc` / `drc` / `route` / `fab` envelopes. `GET /route/status`, `GET /parts`, `GET /nets` replace vision. Route decisions go **in**, copper comes **out** — `POST /route` is a solver call (Freerouting behind a seam). Net classes (audio/power/usb) carry layer preferences; GND/power planes are **pours, not routed nets**.

5. **Validation strategy.** Fast internal kernel checks + **KiCad CLI as trusted oracle** (`kicad-cli sch erc` / `pcb drc --format json`). The first real exporter is `.kicad_pcb` (the "interchange tax"). Golden boards establish parity. **JLCPCB is a rules + file-format test suite** (BOM columns, CPL rotation per-part offset fixtures). Pin the KiCad version in CI; run KiCad in Docker.

6. **Hard vs easy (frontier-model-aware).** See §7.

7. **Build order.** See §8.

8. **Never write:** a brain, a general autorouter, a pour engine, a datasheet parser.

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
        └───────┬──────────────────────┬──────────────────────┬───────────────┘
                │                      │                      │
                │ (seam)               │ (seam)               │ (seam)
                ▼                      ▼                      ▼
        ┌───────────────┐      ┌───────────────┐      ┌───────────────┐
        │  KiCad CLI    │      │  Freerouting  │      │  JLCPCB       │
        │  (trusted     │      │  (solver)     │      │  rules/format │
        │   oracle)     │      │               │      │  test suite   │
        │  Docker,      │      │  behind       │      │  BOM/CPL      │
        │  pinned ver   │      │  POST /route  │      │  fixtures     │
        └───────────────┘      └───────────────┘      └───────────────┘
```

### 3.2 Seams (dependencies are adapters)

Every external dependency lives behind a **seam** — an interface we can swap without touching the kernel.

| Adapter | Seam | Direction | Notes |
|---------|------|-----------|-------|
| p5/SVG view | `POST /render/*` → SVG/PNG/ASCII | out | projections, never stored |
| Freerouting | `POST /route` | in/out | solver call; copper returns |
| KiCad CLI | `kicad-cli sch erc` / `pcb drc` | in | trusted oracle, JSON `--format json` |
| `.kicad_pcb` exporter | `GET /export/kicad` | out | interchange tax; first real exporter |
| Gerber/drill exporter | `GET /export/gerber` | out | RS-274X + Excellon |
| BOM/CPL exporter | `GET /export/bom` / `GET /export/cpl` | out | JLCPCB format fixtures |

### 3.3 What the kernel is NOT

- No chat / conversational agent
- No MCP server
- No ML model
- No general autorouter
- No pour engine (v1)
- No datasheet parser
- No "allowed parts" menu enforcement

The kernel is deliberately dumb: it stores, mutates, validates, and exports a typed document.

---

## 4. Document Schema

### 4.1 Project Document (top level)

```json
{
  "id": "proj_8f3a2c",
  "schema_version": 1,
  "intent": {
    "name": "IMIX-compatible mixer clone",
    "description": "Compact opamp-based audio mixer, Eurorack 3U, 4HP.",
    "goals": ["match Bread Modular IMIX behavior", "JLCPCB-fab-ready"],
    "notes": []
  },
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

---

## 5. API Surface

### 5.1 Conventions

- Base: `https://host/api/v1`
- All bodies JSON; all responses JSON.
- Mutations append to `history` (op log).
- `401/403` for auth; `409` for lock conflicts; `422` for validation failure (with structured errors).

### 5.2 Endpoints

| Method | Path | Purpose |
|--------|------|---------|
| `POST` | `/projects` | create project |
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
| `POST` | `/route` | route (solver call behind seam) |
| `GET` | `/route/status` | route progress + result (replaces vision) |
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
- **Golden boards** measure parity (see §10): we only trust an exporter when its output matches a known-good board.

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
| **HARD** | Copper pours · trusted DRC · push-and-shove routing · fab folklore · datasheet-correct footprints · concurrent human+agent merging (op log + locks) | Requires judgment, accumulated domain knowledge, and concurrency discipline |

**Frontier-model awareness:** the "easy" tier is the kind of thing models already do well — deterministic, well-documented, self-testable. The "hard" tier is where domain folklore and judgment live, and where a dumb-kernel + oracle strategy pays off: we let KiCad/Freerouting carry the hard knowledge and we encode only the seams.

---

## 8. Build Order

| # | Milestone | Deliverables |
|---|-----------|--------------|
| 1 | **Doc + HTTP + ERC + wiring SVG** | typed document, mutation API, op log, internal ERC, wiring SVG projection |
| 2 | **Footprints + preview + place + board SVG** | footprint validation, placement ops, board SVG/PNG projection |
| 3 | **BOM + CPL with rotation fixture suite** | BOM/CPL exporters, JLCPCB rotation fixtures |
| 4 | **Trace/via model + pad DRC + rats** | copper trace/via model, pad-level DRC, ratsnest/airwires |
| 5 | **Gerber + drill of pads/traces** | RS-274X + Excellon exporter, diff vs known viewer |
| 6 | **Freerouting behind `POST /route`** | solver seam, route status, copper-out |
| 7 | **Pours (last, or never in v1)** | copper pour support — explicitly deferred |

---

## 9. Design Principles

1. **One API, two clients.** Humans and agents share the exact same REST surface. Divergence is a bug.
2. **Checks are the eyes.** Structured check envelopes replace vision for agents. `GET /checks`, `GET /parts`, `GET /nets`, `GET /route/status` are how an agent "sees" the board.
3. **Locks over undo-wars.** Append-only op log + locks, not last-write-wins merging.
4. **Recipes over genius.** Shipped parts are samples; geometry is validated, never invented. No datasheet parser in-kernel.
5. **Fab files are tests.** JLCPCB BOM/CPL/Gerber output is verified as a test suite, not an afterthought.
6. **Dependencies are adapters.** KiCad, Freerouting, JLCPCB all live behind replaceable seams.
7. **Every geometry exporter is guilty until a golden board matches.** No exporter ships without golden-board parity.

---

## 10. Golden Boards

We validate all geometry exporters and fab outputs against the **Bread Modular KiCad projects**:

- **Repo:** https://github.com/bread-modular/bread-modular

### 10.1 Milestone order

| # | Board | Notes |
|---|-------|-------|
| 1 | **IMIX** | compact opamp-based mixer; **production files already exist** — our starting golden board |
| 2 | **8bit** | |
| 3 | **4mix** | |
| 4 | **16bit** | |
| 5 | **32bit** | |

### 10.2 Parity definition

A golden board "matches" when, for a given board:

- `GET /export/kicad` output passes the oracle (`kicad-cli pcb drc`) with the **same** error/warning set as the reference.
- Gerber + drill output **diffs clean** against the reference production files (or a known-good viewer render).
- BOM/CPL output matches the reference JLCPCB files in columns, order, and rotation offsets.

### 10.3 How a new golden board is added

1. Import the reference KiCad project.
2. Author the equivalent document (parts, footprints, nets, placements) via the API.
3. Export and diff against reference files.
4. Record any remaining deltas as **known gaps** in the milestone plan.

> The next engineer extends this section with concrete golden-board milestone planning: fixture selection, per-board acceptance criteria, and a parity tracker.

---

## 11. Explicit Non-Goals (v1)

- ❌ A general autorouter (only Freerouting behind `POST /route`)
- ❌ A pour engine (deferred to last, or never in v1)
- ❌ A datasheet parser
- ❌ A "brain" / in-kernel AI model
- ❌ Chat or MCP interface
