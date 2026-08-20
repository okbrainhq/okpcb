# OKPCB

An open PCB-design **kernel** (Rust), a revision-coherent **HTTP API** (Axum), and a
**browser editor** (React + Vite + TypeScript) that together let a human design,
route, and manufacture a real board.

The reference ("golden") board is the **Bread Modular IMIX v2.0.0** — 58 parts,
32 nets plus 1 no-connect — targeted at the **JLC PCB / PCBA** fabrication profile.

## What this is, in one paragraph

OKPCB is a correct-by-construction PCB toolchain. A project is created and
validated from a frozen design (assets, board policy, parts, nets, placement),
then a **human routes every trace and via by hand in the browser** — there is no
auto-router. Once routing is clean, a finalize step computes the internal power
planes from the finished copper, and you export **Gerber + BOM + CPL** for JLC.

The workflow in one line:

> **create/validate → HUMAN ROUTES → finalize planes → export Gerber + BOM + CPL**

## What's completed vs. not

| Area | Status | Notes |
| ---- | ------ | ----- |
| Kernel + API | ✅ Complete | `crates/` Rust kernel + Axum API; binary `okpcb-server`; 400+ tests green |
| IMIX setup | ✅ Complete | `okpcb-imix-gen` emits deterministic `fixtures/imix/`; `api-script.jsonl` is the full public-API replay (assets, board policy, 58 parts, 32 nets, placement, JLC fab profile) |
| Web editor | ✅ Complete | `web/` (React + Vite + TS, generated typed client): read-only viewer **+ route tool + via tool + placement inspector + export buttons**; 95 tests green |
| Finalize tool | ✅ Complete | `okpcb-imix-finalize` computes `In1.Cu` (GND) / `In2.Cu` (V_SUPPLY) planes with antipads from the final copper — run **after** routing |
| Exports | ✅ Complete | BOM / CPL / Gerber via `GET /api/v1/projects/{id}/export/{bom.csv,cpl.csv,gerber.zip}` (JLC PCBA profile) |
| Auto-router | 🚫 Abandoned | Stalled on 4 nets; see `docs/phase7-wp4-status.md`. **Routing is a human task by design** — projects are created with zero traces/vias/planes |

Deferred web features (documented, not implemented): **undo**, **wiring editing**,
and **Playwright E2E**.

## Quickstart (this host)

A real IMIX project already exists on this host in SQLite at
`/home/arunoda/.okbrain/imix.sqlite` (project id
`proj_01M0EP2AJTPSE2A8A5Q0B201TF`, 16/16 replay checks passed, ERC + placement
clean, 32 unrouted nets / 117 airwires, 0 vias). You can skip straight to routing.

### 1. Build the server

```sh
CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo build -p okpcb-api
```

The `CARGO_*` env vars are a disk-space tip for this host; if you hit `ENOSPC`,
run `cargo clean` first.

### 2. Start the server

```sh
OKPCB_DB=/home/arunoda/.okbrain/imix.sqlite \
OKPCB_BIND=127.0.0.1:8080 \
OKPCB_LEASE_TTL_SECONDS=3600 \
  ./target/debug/okpcb-server
```

Environment variables (read from `crates/api/src/main.rs` / `config.rs`):

| Var | Default | Meaning |
| --- | ------- | ------- |
| `OKPCB_DB` | `okpcb.sqlite` | SQLite database path |
| `OKPCB_BIND` | `127.0.0.1:8080` | Bind address |
| `OKPCB_LEASE_TTL_SECONDS` | `60` | Cooperative-edit lease TTL (bounded `1..=3600`) |

### 3. Start the web UI

```sh
corepack enable
pnpm --dir web install --frozen-lockfile
pnpm --dir web dev --host 127.0.0.1 --port 5173 --strictPort
```

(Equivalently: `cd web && pnpm install --frozen-lockfile && pnpm dev`.) Node is
pinned to `22.22.1` and pnpm to `9.15.4`. Vite proxies `/api/v1` →
`http://127.0.0.1:8080` (override with `OKPCB_API_ORIGIN`, see
`web/vite.config.ts`).

### 4. Open the board

```
http://localhost:5173/projects/proj_01M0EP2AJTPSE2A8A5Q0B201TF/board
```

There is **no project list endpoint** — open a project by URL
`/projects/:id/board`, or create a fresh one at `/projects/new`.

## How to route

The board opens with a **ratsnest overlay**: thin lines ("airwires") connecting
pads that still need to be connected. Your job is to replace every airwire with
real copper. The route toolbar has three tools: **Select**, **Route**, **Via**.

### Route a trace

1. Click **Route** in the toolbar.
2. **Pick a net** — from the `Net` dropdown, from the **Nets** panel, or by
   clicking an airwire directly on the board.
3. **Choose a layer** — `F.Cu` (front) or `B.Cu` (back) — and a **width** in µm.
   Width defaults to the net class's `track_width_um` and is editable.
4. **Click points on the board** to place vertices. Clicks snap to a **100 µm
   grid** (board world coordinates, Y-up). The first click starts the trace; each
   following click adds a vertex.
5. Click **Check** to dry-run the exact draft through the kernel
   (`/copper/candidates/check`). The UI shows **legal / no**, a **collision
   count**, and any diagnostics. *The client computes no geometry — all legality
   comes from the kernel.*
6. Click **Commit** to send a single `/ops` envelope containing the *same*
   candidate object that was checked, then refetch the board.

### Place a via

1. Click **Via** in the toolbar, pick a net.
2. Set **Via Ø µm** (default `600`) and **Drill µm** (default `300`).
3. Click the board to place the barrel (it spans `F.Cu`..`B.Cu`).
4. **Check** then **Commit** as above.

### Edit or delete existing copper

Switch to **Select**, then click an existing trace or via. The toolbar shows
**Edit** (re-route it, or move a vertex; polyline editing supports only `F.Cu` /
`B.Cu` and does not offer arcs) and **Delete**.

### Lease & revision rules

- Entering **Route** or **Via** acquires the project lease with
  `author = human:web:<session>`. One editor at a time — a second editor sees
  "Another author holds the lease — read-only."
- A `409 REVISION_CONFLICT` preserves your draft and shows a **Reapply** dialog
  (new op id against the new revision); **Discard** throws the draft away.

Stop when the **Checks** panel shows **Route: 0 unrouted** and **DRC** clean.

## Verify: the Checks panel

The **Checks** panel renders five server-authoritative sections (from
`/checks`): **ERC**, **Placement**, **DRC**, **Route**, and **Fab**. Each shows a
status badge plus errors/warnings; clicking **Focus** on a located diagnostic
zooms the board to that point.

- **ERC / Placement** are already clean on the IMIX setup.
- **Route** counts remaining **unrouted nets** and **airwires**.
- **DRC** reports clearance/design-rule violations.
- **Fab** reports manufacturing (CAM) issues.

If an **export** returns `422` ("project is not manufacturable") with a
`FAB_CAM_OPEN` diagnostic, it means you are **still unrouted** — that net has an
open connection in the CAM output. Finish routing first.

## Finalize + export

After routing (0 unrouted, DRC clean), compute the internal power planes:

```sh
cargo run -p okpcb-imix-gen --bin okpcb-imix-finalize -- \
    --project-id proj_01M0EP2AJTPSE2A8A5Q0B201TF \
    --base-url http://127.0.0.1:8080
```

Flags (from `crates/imix-gen/src/bin/okpcb-imix-finalize.rs`):

- `--project-id <id>` — **required**.
- `--base-url <url>` — optional, default `http://127.0.0.1:8080`.

This reads the project snapshot **over HTTP** (there is no `--db` flag), computes
the `In1.Cu` (GND) and `In2.Cu` (V_SUPPLY) plane regions with antipads from the
*finished* copper, and prints:

- the plane **operation envelope** on **stdout** (save it, e.g. `> planes.json`),
- an "apply with:" `curl` command and the export URLs on **stderr**.

Apply it (the exact command is printed for you):

```sh
curl -sS -X POST 'http://127.0.0.1:8080/api/v1/projects/proj_01M0EP2AJTPSE2A8A5Q0B201TF/ops' \
  -H 'content-type: application/json' --data-binary @planes.json
```

Then export — click **BOM** / **CPL** / **Gerber** in the UI header, or fetch the
same bytes with `curl` (or `node` `fetch`, since this host has no `curl`):

```sh
curl -OJ http://127.0.0.1:8080/api/v1/projects/proj_01M0EP2AJTPSE2A8A5Q0B201TF/export/bom.csv
curl -OJ http://127.0.0.1:8080/api/v1/projects/proj_01M0EP2AJTPSE2A8A5Q0B201TF/export/cpl.csv
curl -OJ http://127.0.0.1:8080/api/v1/projects/proj_01M0EP2AJTPSE2A8A5Q0B201TF/export/gerber.zip
```

The three files:

| File | What it is |
| ---- | ---------- |
| `gerber.zip` | Copper/mask/paste/silk/drill Gerber layers, zipped |
| `bom.csv` | Bill of materials (parts + designators + values) |
| `cpl.csv` | Component placement list (centroids + rotations) |

JLC PCBA wants all three: upload `gerber.zip` + `bom.csv` + `cpl.csv`.

## Recreating the project from scratch

The canonical replay is the Rust harness (no `curl` needed) — it re-runs the
frozen `fixtures/imix/api-script.jsonl` through the API and checks every recorded
`expect_status`:

```sh
cargo test -p okpcb-api imix_setup_replay
```

For a **live server**, use the shell runner (needs `curl`, `jq`, `sha256sum`):

```sh
OKPCB_DB=/tmp/imix.sqlite OKPCB_BIND=127.0.0.1:8080 cargo run -p okpcb-api &
scripts/replay-imix-setup.sh http://127.0.0.1:8080 fixtures/imix
```

To regenerate the fixtures themselves (deterministic, byte-identical):

```sh
cargo run -p okpcb-imix-gen            # writes fixtures/imix/
cargo run -p okpcb-imix-gen -- --out /some/other/dir
```

The expected final state is encoded in `fixtures/imix/expected-semantics.json`
(58 parts, 32 nets + 1 no-connect, ERC + placement clean, **all nets unrouted** —
routing is intentionally absent from the setup).

## Troubleshooting

| Symptom | Fix |
| ------- | --- |
| `Address already in use` on `8080` / `5173` | Pick a different `OKPCB_BIND` (and update `OKPCB_API_ORIGIN`) or a different Vite `--port` |
| `curl: command not found` | This host has no `curl` — use `node` `fetch`, or the `cargo test -p okpcb-api imix_setup_replay` harness |
| `ENOSPC` during `cargo build` | `cargo clean`, then rebuild with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0` |
| Stale checkout / weird build state | `git reset --hard trunk-redesign` |
| Lease expires while routing | Raise `OKPCB_LEASE_TTL_SECONDS` (e.g. `3600`) on the **server** process |
| Can't find the project list | There is none — open `/projects/:id/board` directly (or `/projects/new` to create) |

## Further reading

- [`DESIGN.md`](DESIGN.md) — architecture and design decisions
- [`docs/phase8-plan.md`](docs/phase8-plan.md) — the browser editor plan
- [`web/README.md`](web/README.md) — web app layout, scripts, and route-tool details
- [`fixtures/imix/README.md`](fixtures/imix/README.md) — IMIX fixture provenance and replay
- [`docs/phase7-wp4-status.md`](docs/phase7-wp4-status.md) — why routing is a human task
