# AI-Agent PCB Design Tools — Research Record

- **Conversation ID:** `97ae9295-38d3-4b05-a21e-a1fb2fa671d4`
- **Date:** 2026-08-14
- **Note:** Full history can be recovered by searching this conversation (id above) with the conversation search tool.

## Original Request

Design a PCB design tool for the AI-agent era. It should be web-hosted and targeted at modular synth electronics (Eurorack-scale, 4-layer boards, SMDs, MCUs like RP2350/ESP32). Both agents and humans must be able to interact with it — agents primarily *without vision*. Minimal dependencies. No coding yet — this was a pure exploration/design exercise.

## Evolution of the Design

### Core Inversion
- The board is a **DOCUMENT, not a canvas**.
- A **"dumb kernel"**: a typed board document + HTTP JSON mutation API + validators + exporters.
- No AI models inside, no chat, no MCP.
- The same REST surface serves humans and agents — *"if the UI can do it and curl cannot, the design is wrong."*

### One Document With Layers
- **Intent** — what the designer wants.
- **Circuit** — parts / pins / nets.
- **Board** — outline / stackup / placements / copper.
- **Fab** — LCSC ids, DNP, rotation offsets.
- **Locks** — concurrency guards.
- **History** — append-only op log, git-friendly.

### Parts Are Files, Not a Menu
- `part_type` JSON with symbol (pins), footprint (pads/holes/silk/courtyard), fab (lcsc, rotation_offset, dnp).
- Agent-authored via `POST /part-types` and `POST /footprints`.
- The kernel validates **geometry only** — it never invents.
- Shipped parts are **samples, not an allowed set**.
- Datasheet parsing is **NOT** a kernel feature.

### Views Are Projections, Never Stored
- Wiring SVG, board SVG/PNG, occupancy ASCII grid — all derived, never persisted.
- p5/canvas browser client sends the same HTTP ops as agents.
- PNG rasterization is optional (for agent vision).

### Checks Are the Eyes
- `GET /checks` returns structured erc/drc/route/fab envelopes.
- `GET /route/status`, `GET /parts`, `GET /nets` replace vision.
- Route decisions in, copper out — `POST /route` is a solver call (Freerouting behind a seam).
- Net classes (audio/power/usb) with layer preferences.
- GND/power planes are pours, not routed nets.

### Hard vs. Easy (Frontier-Model-Aware)
- **EASY:** REST/JSON store, SVG views, BOM CSV, wiring ERC, package generators.
- **MEDIUM:** Gerber RS-274X + Excellon drill, CPL rotation offsets.
- **HARD:** copper pours, trusted DRC, push-and-shove routing, fab folklore, datasheet-correct footprints, concurrent human+agent merging (op log + locks).

### Build Order
1. doc + HTTP + ERC + wiring SVG
2. footprints + preview + place + board SVG
3. BOM + CPL with rotation fixture suite
4. trace/via model + pad DRC + rats
5. Gerber + drill of pads/traces, diff vs known viewer
6. Freerouting behind `POST /route`
7. pours last or never in v1

### NEVER Write
- a brain
- a general autorouter
- a pour engine
- a datasheet parser

### Design Principles
- One API, two clients.
- Checks are the eyes.
- Locks over undo-wars.
- Recipes over genius.
- Fab files are tests.
- Dependencies are adapters.

## Sources Looked At

- https://gitcad.xyz — text-as-source CAD
- https://github.com/tscircuit/circuit-json — Circuit JSON intermediate
- https://devbisme.github.io/skidl/ — parts+nets+ERC netlist approach
- https://github.com/tscircuit/circuit-to-svg — Circuit JSON → SVG projection
- https://github.com/freerouting/freerouting — routing solver
- https://jlcpcb.com/help/article/how-to-generate-the-bom-and-centroid-file-from-kicad — BOM + CPL format
- https://jlcpcb.com/help/article/advice-for-bom-and-cpl-files-preparation — CPL rotation advice
- https://arxiv.org/html/2607.05915 — agents poking an engine + DRC beats guessing
- https://github.com/bread-modular/bread-modular — Golden Boards validation target; IMIX first, then 8bit/4mix/16bit/32bit

## Where This Lives Now

The agreed decisions were encoded into `DESIGN.md` at the repo root by a follow-up chat (conversation id `ddf81f7b-24dd-4273-a6d8-22fe368ab2ca`). A follow-up chat "Extending AI-Agent PCB Design Documentation" (conversation id `48a7a61a-e1a6-497e-9020-87b802654254`) is extending that document (golden-board milestone planning).
