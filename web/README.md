# OKPCB browser editor (Phase 8, stage B — human routing)

A revision-coherent TypeScript/React client of the OKPCB v1 API. It renders the
kernel wiring/board SVGs, the Parts/Nets/Checks panels, and the ratsnest
overlay at one coherent revision, and now ships the **mutation pipeline** so a
human can route copper, edit placements, and export manufacturing files.

> **Stage B.** This build adds operation builders, the frozen-envelope
> validate→commit state machine, the cooperative lease, the route/via tool, a
> placement inspector, and BOM/CPL/Gerber exports. The read-only foundation
> (stage A) remains: project creation and every persistent edit go through the
> single public `/ops` envelope.

## Layout

- `src/api/` — the generated client and its thin typed boundary
  (`client.ts`, `wire.ts`, `errors.ts`, `media.ts`, `downloads.ts`,
  `revision-bundle.ts`, `mutations.ts`, `exports.ts`). No `fetch` is allowed
  outside this directory.
- `src/api/generated/v1.ts` — generated offline from `spec/v1/openapi.yaml`;
  never edited by hand (`api:check` owns its drift).
- `src/operations/` — the mutation pipeline: `op-id.ts` (stable `op_<uuid>`
  ids), `builders.ts` (34 typed operation constructors + an exhaustive
  `never`-asserted switch over the generated union), `submit.ts` (frozen
  envelope + validate→commit state machine + conflict outcomes), and
  `lease-session.ts` (acquire/renew/release).
- `src/render/` — kernel SVG verification/sanitization and presentation-only
  coordinate transforms.
- `src/state/` — ephemeral (Zustand) interaction state only. Project data lives
  in the TanStack Query cache as copies of server projections.
- `src/features/` — the board/wiring views, panels, and the route tool.
- `scripts/` — deterministic offline codegen and its drift gate.

## Route tool workflow

1. Open a project's **Board** view. Choose **Route** (polyline) or **Via** from
   the route toolbar.
2. Pick a net — either from the dropdown (or the **Nets** panel, or by clicking
   an airwire in the ratsnest overlay). The track/via dimensions default to the
   net's class and are editable.
3. **Route**: click the canvas to drop vertices (snapped to a 100 µm grid, board
   world Y-up). **Via**: click to place the barrel.
4. Click **Check** to dry-run the exact draft through
   `/copper/candidates/check`; the server returns `legal`, collisions, and
   diagnostics (the client computes no geometry).
5. Click **Commit** to send one `/ops` envelope with the _same_ candidate object
   that was checked, then invalidate + refetch the coherent bundle (never an
   optimistic cache patch).
6. In **Select** mode, click an existing trace/via to **Edit** or **Delete** it.
   Editing a trace routes `update_trace` (with its own id in `ignore_objects`);
   arcs are not offered for polyline editing.

Every persistent change is one public operation envelope via `/ops`. The
envelope is serialized exactly once and its bytes are reused for
validate/commit/retry, so an uncertain-outcome retry is byte-identical under the
same `op_id`. `409 REVISION_CONFLICT` preserves the draft and requires an
explicit **Reapply** (new `op_id` + new `expected_revision`); `OP_ID_CONFLICT`
stops; `LEASE_CONFLICT` is read-only wait; `422` shows the server
path/message/diagnostics.

## Leases

Entering the route or via tool acquires the cooperative project lease with
`author = human:web:<sessionStorage uuid>` (stable per tab, distinct across
tabs). The client renews ahead of the server-reported `expires_at` and releases
best-effort on tool exit/unmount. Correctness relies on server expiry, not
`beforeunload`.

The server default lease TTL is **60 s**; it is configurable via the
`OKPCB_LEASE_TTL_SECONDS` env var (bounded `1..=3600`) on the API process, not
the browser.

## Exports

The **BOM**, **CPL**, and **Gerber** buttons in the header fetch the exact
endpoint bytes as a Blob, honor the server `Content-Disposition` filename, and
download via a temporary object URL. The browser never builds, edits, reparses,
or repackages manufacturing files. A `422 SEMANTIC_INVALID` is shown with the
server's fab diagnostics.

## Deferred (not yet in this stage)

- **Undo** (compensating-operation recipes; §10).
- **Wiring editing** — the wiring view remains read-only.
- **Playwright E2E** (real-stack curl-equivalence + IMIX browser cases).
- **Multi-tab mutation serialization** — a second tab is governed by
  revision/lease conflicts; `BroadcastChannel` refetch prompting is not wired.

## Prerequisites

Node and pnpm are pinned exactly; install with a frozen lockfile:

```sh
corepack enable
pnpm --dir web install --frozen-lockfile
```

`.node-version` pins Node `22.22.1`; `packageManager` pins pnpm `9.15.4`.

## Local development (two terminals)

From the repository root, start the API:

```sh
OKPCB_DB=/tmp/okpcb-phase8-dev.sqlite \
OKPCB_BIND=127.0.0.1:8080 \
  cargo run --locked -p okpcb-api
```

Then start the dev server:

```sh
OKPCB_API_ORIGIN=http://127.0.0.1:8080 \
  pnpm --dir web dev --host 127.0.0.1 --port 5173 --strictPort
```

Open <http://127.0.0.1:5173/projects/new>. The browser talks only to
`/api/v1`; Vite alone knows the proxied Axum origin (default
`http://127.0.0.1:8080`). No CORS or credentials are introduced.

## Scripts

Run all of these from `web/` (or prefix with `pnpm --dir web`):

| Command             | What it does                                                     |
| ------------------- | ---------------------------------------------------------------- |
| `pnpm dev`          | Vite dev server with the `/api/v1` proxy                         |
| `pnpm build`        | `tsc --noEmit` then a production `vite build` into `dist/`       |
| `pnpm typecheck`    | TypeScript strict check (no emit)                                |
| `pnpm lint`         | ESLint (type-aware, React Hooks, TanStack Query) — zero warnings |
| `pnpm format:check` | Prettier check                                                   |
| `pnpm test:unit`    | Vitest unit + MSW component tests                                |
| `pnpm api:generate` | Regenerate `src/api/generated/v1.ts` offline                     |
| `pnpm api:check`    | Regenerate to a temp file and byte-compare (drift gate)          |

## Generated client

`pnpm api:generate` reads `spec/v1/openapi.yaml` plus its transitively
referenced `spec/v1/schemas/*`, rewrites only the canonical
`https://okpcb.dev/spec/v1/schemas/<file>` prefix to the checked-in files, and
denies all other network access. The output header records a SHA-256 source
digest, so `pnpm api:check` detects any spec/tool/formatting drift.
