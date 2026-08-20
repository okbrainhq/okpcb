# OKPCB browser editor (Phase 8, stage A — read-only)

A read-only, revision-coherent TypeScript/React client of the OKPCB v1 API. It
renders the kernel wiring/board SVGs, the Parts/Nets/Checks panels, and the
ratsnest overlay at one coherent revision, with no mutation path.

> **Stage A (read-only).** Mutation (route tool, exports, operation
> submission) lands in stage B. This build only creates projects
> (`POST /projects`) and reads the lease; every other persistent action is
> disabled or omitted.

## Layout

- `src/api/` — the generated client and its thin typed boundary
  (`client.ts`, `wire.ts`, `errors.ts`, `media.ts`, `downloads.ts`,
  `revision-bundle.ts`). No `fetch` is allowed outside this directory.
- `src/api/generated/v1.ts` — generated offline from `spec/v1/openapi.yaml`;
  never edited by hand.
- `src/render/` — kernel SVG verification/sanitization and presentation-only
  coordinate transforms.
- `src/state/` — ephemeral (Zustand) interaction state only: pan/zoom, layer
  visibility, hover/selection, panel choice. Nothing here persists to the API.
- `src/features/` — the board/wiring views and the Parts/Nets/Checks panels.
- `scripts/` — deterministic offline codegen (`generate-api.mjs`) and its drift
  gate (`check-generated-api.mjs`).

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
