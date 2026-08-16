# Phase 8 Implementation Plan — Browser Editor

## 0. Scope and governing constraints

Phase 8 implements DESIGN.md §9 item 10: the browser editor. The editor is a TypeScript/Vite/React client of the already-proven Rust/Axum kernel and public v1 API; it does not add a second domain model, geometry engine, reducer, persistence path, or export path.

The implementation MUST preserve the architecture established in Phases 1–7:

- Every persistent user action submits the same public operation envelope accepted by the reducer/API. There is no privileged editor-only mutation endpoint or direct database access.
- Persistent state and authoritative derived facts come back from API projections. The browser may cache responses for presentation, but MUST invalidate/refetch after accepted operations rather than deriving authoritative project state locally.
- Kernel-generated SVG, integer-coordinate geometry, checks, spatial queries, clearance measurements, connectivity, and exports remain authoritative. Browser calculations are limited to presentation transforms, hit display, pointer-to-view coordinates, and ephemeral previews.
- UI state is explicitly split into ephemeral interaction state and persisted project state. Ephemeral state never enters an operation unless the user commits a supported edit gesture.
- Optimistic concurrency is revision-based. A stale write is never silently replayed against a newer revision.
- Undo is a new compensating public operation, not history deletion, reducer rewind, database rollback, or a hidden editor stack.
- The generated OpenAPI client is the sole handwritten UI boundary to v1 HTTP DTOs; tests compare actual request bodies against canonical public envelopes.

### Deliverable boundary

This phase adds only the browser application, its generated API bindings/configuration, browser-focused tests, and CI wiring. It does not change kernel semantics or create new persistent operation kinds. If a desired gesture cannot be expressed by an operation already specified and implemented by Phase 8's baseline, the control is omitted/disabled and the gap is reported rather than implemented through a client-only path.

---

## 1. Entry gates and contract reconciliation

Phase 8 starts only after the Phase 1–7 acceptance chains are green and all reducer operation variants in `spec/v1/schemas/operations.schema.json` are enabled. The editor must not compensate for an unfinished API.

### 1.1 Code-generation readiness gate

Before UI implementation, run an offline OpenAPI-generation probe. The approved Phase 8 baseline must provide, in `spec/v1/openapi.yaml`, enough binding metadata for a generator to express the real API without casts or handwritten endpoint types:

- every `{id}`, `{version}`, and `{netId}` path parameter;
- the approved Phase 5 query encodings for `/spatial` and `/clearance`;
- the `author` query parameter used to release a lease;
- success responses for JSON, `image/svg+xml`, `image/png`, `text/plain`, `text/csv`, and `application/zip`;
- `204` lease responses and the shared JSON `ErrorEnvelope` on `404`, `409`, and `422` where applicable;
- the `ETag` response header on project reads and `Content-Disposition` on downloads.

The Phase 5 plan already makes the omitted spatial/clearance parameters a prerequisite repair. If any item is still absent, land a separately reviewed, conformance-tested OpenAPI binding repair before Phase 8. Do not hide missing contract metadata in a TypeScript URL builder, `as any`, generated-file patch, or second DTO declaration. This gate may add OpenAPI description metadata but must not change a frozen v1 payload or domain semantic.

The generation probe resolves the canonical `https://okpcb.dev/spec/v1/schemas/...` references from the checked-in `spec/v1/schemas/` directory and denies all other network access. Code generation must therefore work offline and from a clean checkout.

### 1.2 API behavior gate

Pin browser integration tests against these already-proven behaviors:

- all JSON read models and the root SVG `data-revision` identify their source revision;
- `POST /projects/:id/ops` and `/ops/validate` accept the exact same `OperationEnvelope`;
- stale revisions return `409 REVISION_CONFLICT` with `error.current_revision`;
- idempotency and lease conflicts return `409 OP_ID_CONFLICT` and `409 LEASE_CONFLICT` respectively;
- structural and semantic failures return `422 SCHEMA_INVALID` or `422 SEMANTIC_INVALID` with a JSON Pointer and diagnostics;
- lease acquire/read/release behavior matches the checked-in generated `LeaseRequest` and `LeaseState` types—no client-assumed TTL field;
- render and export endpoints return raw media, never JSON wrappers.

If a response cannot be associated with a revision where the contract promises one, or generated client types cannot represent an endpoint, Phase 8 is blocked rather than permitted to guess.

---

## 2. Repository additions

Use a self-contained `web/` package. `dist/`, `node_modules/`, coverage, Playwright output, and temporary bundled specs are generated and ignored; the generated TypeScript API contract and package lock are committed.

```text
.
├── .github/
│   └── workflows/
│       └── phase8.yml                         # frontend + real-API browser CI
└── web/
    ├── .env.example                           # VITE_OKPCB_API_BASE=/api/v1
    ├── .gitignore
    ├── .node-version                          # exact supported Node patch
    ├── README.md                              # dev/build/test and same-origin hosting
    ├── index.html
    ├── package.json                           # exact packageManager and scripts
    ├── pnpm-lock.yaml
    ├── tsconfig.json
    ├── tsconfig.app.json
    ├── tsconfig.node.json
    ├── vite.config.ts                         # /api/v1 proxy to loopback Axum
    ├── vitest.config.ts
    ├── playwright.config.ts
    ├── eslint.config.js
    ├── scripts/
    │   ├── generate-api.mjs                   # offline ref resolver + openapi-typescript
    │   └── check-generated-api.mjs            # regenerate to temp and byte-compare
    ├── src/
    │   ├── main.tsx
    │   ├── app/
    │   │   ├── App.tsx
    │   │   ├── router.tsx                     # /projects/new, /projects/:id/{wiring,board}
    │   │   ├── providers.tsx                  # QueryClient, error boundary, ephemeral store
    │   │   └── styles.css
    │   ├── api/
    │   │   ├── generated/
    │   │   │   └── v1.ts                      # generated; never edited by hand
    │   │   ├── client.ts                      # openapi-fetch setup only
    │   │   ├── wire.ts                        # aliases derived from generated paths
    │   │   ├── errors.ts                      # typed ErrorEnvelope classification
    │   │   ├── media.ts                       # typed SVG/text/blob response handling
    │   │   ├── downloads.ts                   # Content-Disposition + object URL lifecycle
    │   │   └── revision-bundle.ts             # coherent-revision fetch barrier
    │   ├── operations/
    │   │   ├── builders.ts                    # exhaustive generated Operation constructors
    │   │   ├── submit.ts                      # validate/commit/retry state machine
    │   │   ├── op-id.ts                       # crypto-backed StableId generation
    │   │   ├── compensate.ts                  # before-image → compensating operations
    │   │   └── lease-session.ts               # acquire/renew/release long-edit lease
    │   ├── state/
    │   │   ├── editor-store.ts                # ephemeral interaction state only
    │   │   ├── selection.ts
    │   │   └── viewport.ts
    │   ├── components/
    │   │   ├── AppShell.tsx
    │   │   ├── ProjectHeader.tsx
    │   │   ├── SplitPane.tsx
    │   │   ├── IntegerField.tsx               # integer µm/mdeg input; no float payloads
    │   │   ├── ErrorNotice.tsx
    │   │   ├── ConflictDialog.tsx
    │   │   └── RevisionBadge.tsx
    │   ├── features/
    │   │   ├── projects/                      # create/open/name/revision/history
    │   │   ├── wiring/                        # wiring SVG host + pin/net selection overlay
    │   │   ├── board/                         # board SVG host, layers, tools, overlay
    │   │   ├── parts/                         # part, placement, fab inspectors
    │   │   ├── nets/                          # nets/classes/endpoints/connectivity
    │   │   ├── copper/                        # trace/via/zone/region tools
    │   │   ├── checks/                        # ERC/placement/DRC/route/fab panel
    │   │   ├── inspect/                       # spatial/clearance/candidate probes
    │   │   └── exports/                       # BOM/CPL/Gerber buttons
    │   ├── render/
    │   │   ├── SvgProjection.tsx              # verify/sanitize/mount kernel SVG
    │   │   ├── ProjectionOverlay.tsx           # selection, diagnostics, previews
    │   │   ├── svg-contract.ts                # revision/project/forbidden-node checks
    │   │   └── coordinates.ts                 # viewBox/CSS pointer transform only
    │   ├── test/
    │   │   ├── setup.ts
    │   │   ├── handlers.ts                    # MSW handlers using wire fixtures
    │   │   ├── fixtures/
    │   │   └── render.tsx
    │   └── **/*.test.tsx                      # colocated Vitest component tests
    └── e2e/
        ├── editor-op-is-curl.spec.ts
        ├── support/
        │   ├── real-stack.ts                  # temp DB, real Axum, Vite, teardown
        │   └── seed-two-projects.ts            # public asset/project/op requests only
        └── fixtures/
            ├── part-type.json
            └── footprint.json
```

Do not commit a service worker, offline mutation queue, local project database, copied JSON Schemas, bundled kernel logic, or generated render geometry. Phase 8 is an online client of the loopback v1 API.

### 2.1 Runtime and build choices

- **Package manager:** pnpm, with an exact version in `package.json#packageManager`, a committed `web/pnpm-lock.yaml`, and frozen-lockfile installs.
- **Application:** React + TypeScript with Vite. Enable `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, and project references; production code may not use `any` or unchecked type assertions at the API boundary.
- **Server-state cache:** TanStack Query. It caches API projections and coordinates invalidation; it is not a second project store.
- **Ephemeral UI state:** Zustand (or an equivalently small reducer store) containing only the state enumerated in §5. No project snapshot is copied into it.
- **Contract client:** `openapi-typescript` plus `openapi-fetch`. The former generates `paths`; the latter supplies the fetch runtime typed by those generated paths. No endpoint, parameter, request, or response shape is handwritten.
- **Tests:** Vitest, React Testing Library, user-event, MSW, and Playwright Chromium.
- **Quality:** ESLint with type-aware TypeScript and React Hooks rules, Prettier check, and zero warnings in CI.

All dependencies use exact lockfile resolutions. The implementation commit records reviewed Node/pnpm patch versions; CI reads `.node-version` and `packageManager` rather than floating on `latest`.

### 2.2 Vite and hosting configuration

`VITE_OKPCB_API_BASE` defaults to `/api/v1`. Browser code must not embed `http://localhost:8080`. In development, `vite.config.ts` proxies `/api/v1` without rewriting the prefix to `OKPCB_API_ORIGIN`, defaulting to `http://127.0.0.1:8080`. Configure the preview server identically for E2E.

Production output is a static `web/dist/` artifact. Serve it on loopback behind the same origin that proxies `/api/v1` to Axum; this avoids adding CORS or credentials to v1. Direct cross-origin deployment and a single-binary Axum asset embed are separate deployment decisions, not reasons to alter the domain API in this phase. CI uploads `dist/` only after all generated-contract, unit, and E2E gates pass.

Vite must:

- preserve raw response bodies and `Content-Disposition` headers through the proxy;
- use hashed production assets and no runtime CDN/font dependencies;
- fail the build on missing environment variables other than the documented same-origin default;
- emit no API secret—v1 has no authentication;
- exclude source fixtures and generated temporary OpenAPI bundles from `dist/`.

---

## 3. Generated client and wire contract

### 3.1 Deterministic generation

`pnpm api:generate` performs these steps:

1. Read `spec/v1/openapi.yaml` and calculate a SHA-256 over that file plus the transitively referenced checked-in schemas in sorted canonical path order.
2. Resolve only the exact `https://okpcb.dev/spec/v1/schemas/<file>` prefix to `../spec/v1/schemas/<file>` through a custom resolver; reject path traversal, undeclared files, HTTP fallback, and duplicate schema IDs.
3. Bundle references in a temporary directory without changing payload schemas.
4. Run `openapi-typescript` with deterministic options and a generated header containing the source digest.
5. Format and atomically replace `src/api/generated/v1.ts`.

`pnpm api:check` repeats generation into a temporary file and byte-compares it with the committed output. It fails on spec drift, tool drift, formatting drift, unresolved references, or network use. Generated files are never patched after generation.

### 3.2 DTO aliases and naming

`api/wire.ts` exports aliases by indexing generated `paths`, for example the request body of `POST /projects/{id}/ops`, its `200` response, and the `200` response of `GET /projects/{id}/parts`. This avoids independently declaring `OperationEnvelope`, `Operation`, `ProjectSnapshot`, `PartsResponse`, `ChecksEnvelope`, or `ErrorEnvelope`.

Wire field names remain exact snake_case from the schemas: `expected_revision`, `rotation_mdeg`, `x_um`, `net_class_id`, and so on. Do not introduce a camelCase serialization layer. Form models may temporarily hold text strings, but the operation builder converts them once to generated DTOs and rejects non-integers or values outside JavaScript's safe-integer range before submission. The server remains authoritative for schema and semantic validity.

Integer geometry is retained as integer micrometres/millidegrees. Formatting `1000 µm` as `1.000 mm` is display-only; a displayed decimal is never round-tripped into authoritative state without explicit integer parsing. Revisions are also checked with `Number.isSafeInteger`.

### 3.3 Transport boundary

`api/client.ts` configures one `openapi-fetch` instance with:

- base URL from the validated same-origin configuration;
- `Accept` selected from the generated operation's declared media types;
- `Content-Type: application/json` only for JSON bodies;
- `cache: "no-store"` for mutable projections and SVGs;
- `AbortSignal` support so stale viewport/probe requests are cancelled;
- no `If-Match` invention—`expected_revision` in the envelope is the v1 write precondition.

`media.ts` asks the typed client for text/Blob parsing according to the declared media type. SVG is text, PNG/ZIP is Blob, CSV may be downloaded from a Blob while preserving bytes, and JSON alone is parsed as JSON. A response whose status/media type does not match generated OpenAPI is a protocol error shown separately from a domain rejection.

### 3.4 Error taxonomy

Normalize only generated `ErrorEnvelope` values into a UI `ApiProblem`; retain the original envelope for support details.

| HTTP/code | UI behavior |
|---|---|
| `404 NOT_FOUND` | Project/asset not-found screen; never reinterpret an operation-internal missing reference as 404. |
| `409 REVISION_CONFLICT` | Freeze the draft, refetch a coherent current revision, and open the explicit reapply/discard dialog described in §8. |
| `409 OP_ID_CONFLICT` | Treat as an ID collision or changed retry body; stop automatic retries and show a hard error. |
| `409 LEASE_CONFLICT` | Preserve the draft, refresh lease state, enter read-only/wait mode, and never steal the lease. |
| `422 SCHEMA_INVALID` | Map `error.path` to the matching form field when possible; show the complete pointer/message. |
| `422 SEMANTIC_INVALID` | Show message plus diagnostics and select referenced objects/locations when available. |
| unexpected `5xx`, network loss, invalid JSON/media | Mark commit outcome as unknown; offer only byte-identical idempotent retry or a full refetch. |

DRC diagnostics returned in a successful operation result are not transport errors. Show `diagnostic_delta` immediately, then replace it with the authoritative `/checks` projection for the returned revision.

---

## 4. Screen and UX structure

### 4.1 Routes and application shell

Use client-side routes:

```text
/projects/new
/projects/:projectId/wiring
/projects/:projectId/board
```

`/projects/new` calls the lifecycle endpoint `POST /api/v1/projects` and navigates to the returned ID; project creation is not a board-domain operation. There is no project-list endpoint, so the editor must not fabricate one. A recent-project list, if provided, is explicitly a browser-local convenience containing only IDs/names and is not authoritative.

The shared shell contains:

- project name, project ID, coherent revision, loading/stale indicator, and lease owner;
- Wiring/Board view switch;
- local author label and `strict_drc` commit policy;
- undo button for locally recorded compensating actions;
- Parts, Nets, Checks, and Inspect panel toggles;
- BOM, CPL, and Gerber/Excellon export buttons.

Every drag-only command has an inspector/keyboard alternative. Toolbars use real buttons with names, focus indicators, shortcut help, and `aria-pressed`/`aria-selected` state. Diagnostics and conflicts are announced through an ARIA live region without moving focus unexpectedly.

### 4.2 Endpoint-to-screen map

All paths below are relative to `/api/v1` and are called through the generated client.

| UI area | Reads/probes | Persistent action path |
|---|---|---|
| Project header | `GET /projects/{id}`, `GET /projects/{id}/lease`, optional `GET /projects/{id}/history` | rename through `POST /projects/{id}/ops`; lease through the lease lifecycle routes |
| Wiring view | `GET /projects/{id}/render/wiring.svg`, `/parts`, `/nets`, `/checks`; selected net uses `/nets/{netId}/connectivity` | circuit/net/no-connect operation envelopes through `/ops` |
| Board view | `GET /projects/{id}/render/board.svg`, `/board`, `/copper`, `/ratsnest`, `/checks` | placement/copper/outline/rule operation envelopes through `/ops` |
| Parts panel | `GET /projects/{id}/parts`; placement from `/board`; fab values from `GET /projects/{id}`; exact known asset lookup through `GET /part-types/{id}/versions/{version}` | part, placement, migration, and fab operations through `/ops` |
| Nets panel | `GET /projects/{id}/nets`; selected net `/nets/{netId}/connectivity`; board airwires `/ratsnest` | net, net-class, endpoint, and no-connect operations through `/ops` |
| Checks panel | `GET /projects/{id}/checks` | no special mutation path; fixes use ordinary public operations |
| Spatial inspector | `GET /projects/{id}/spatial?...` | read-only |
| Clearance inspector | `GET /projects/{id}/clearance?...` | read-only |
| Copper draft check | `POST /projects/{id}/copper/candidates/check` | read-only check, followed by the exact ordinary add/update copper operation if committed |
| Generic dry-run | `POST /projects/{id}/ops/validate` with the exact intended envelope | no persistence; commit uses the same body at `/ops` if still current |
| Exports | `GET /projects/{id}/export/bom.csv`, `/export/cpl.csv`, `/export/gerber.zip` | read-only downloads |

The client uses only fields present in each generated response. For example, if `/parts` does not itself contain fab or placement fields, the panel joins the `/parts`, root snapshot, and `/board` projections by stable `part_id` for display; it does not invent missing wire fields.

### 4.3 Wiring workspace

The center displays the kernel wiring SVG. The left tree groups parts and symbol units; the right inspector shows the selected part/pin/net. Required interactions are:

- hover/click a kernel SVG element using stable `data-part-id`, `data-net-id`, pin metadata, and IDs;
- click pins in the projection or endpoint list to stage a visible `add_net`/`update_net` endpoint set;
- mark/unmark an open pin with `set_no_connect`;
- create/edit/remove parts, nets, and net classes from typed forms;
- select a net to fetch exact physical connectivity and remaining endpoints;
- click an ERC diagnostic to select its object references; ERC locations may be null.

There is deliberately no persistent symbol position, freehand schematic wire, or schematic-page operation in v1. Therefore the user cannot drag symbols or store wiring-layout coordinates. The canonical wiring layout remains the kernel projection.

### 4.4 Board workspace

The center displays the kernel board SVG with a separate interactive overlay. A layer palette controls visibility of the existing SVG groups for physical copper, mask, paste, silk, fab, courtyard, drills, outline, regions, traces, vias, and nonconductive zone intents. Layer visibility is ephemeral.

Board tools:

- **Select/pan:** object selection, marquee selection, pan, zoom, fit board, and inspect.
- **Place/move:** drag an unplaced part to create `place_part`; drag a placement to create `move_part`; inspector/keyboard controls rotate, flip, or unplace.
- **Route:** collect explicit line/arc path data for a trace, show a draft, send the complete draft to the candidate checker, then commit `add_trace` or `update_trace`. This is manual authoring, never autorouting.
- **Via:** stage exact position, diameter, drill, net, and span; candidate-check before add/update.
- **Zone intent:** manually author/edit the metadata boundary and thermal policy. The UI must label this as nonconductive intent.
- **Conductive region:** manually author/edit exact rings and holes, candidate-check them, and commit explicit region copper. There is no fill/pour button and no automatic region generation.
- **Outline:** manually edit the complete contour set and dry-run `set_outline` before commit.
- **Probe:** issue viewport or marquee `/spatial` queries and point/path `/clearance` queries.

A multi-selection placement move is one atomic envelope containing one `move_part` per selected part, in a deterministic `part_id` order. The browser may translate the selected user-authored positions by the pointer delta to create the proposal, but it must dry-run the exact envelope and must never compute placement legality itself.

### 4.5 Parts and nets panels

The Parts panel provides:

- reference/value/asset/package variant fields;
- exact asset-reference lookup by ID/version and digest display;
- placement position in integer µm, rotation in integer mdeg, and side;
- LCSC part, DNP, and assembly rotation offset;
- explicit dependency warning before remove or asset migration.

There is no asset search/list endpoint. Users enter or paste an exact immutable asset identity; the client verifies it with the public versioned GET. Asset authoring UI is out of scope, so Phase 8 does not add a lifecycle shortcut around `POST /part-types` or `POST /footprints`.

The Nets panel provides:

- net name/class and exact pin endpoint membership;
- net-class widths, clearances, via dimensions, and layer preference;
- connectivity completeness, components, remaining endpoints, and shorts for the selected net;
- ratsnest count and exact airwire data for the board overlay;
- explicit no-connect state from the root snapshot.

Editing endpoint membership replaces the complete `Net` using `update_net`; the browser does not submit an invented `connect_pin` operation.

### 4.6 Checks panel

Render the five authoritative sections from `/checks`: ERC, placement, DRC, route, and fab. Preserve server order and identifiers. Filters by status/code are presentation-only.

For each diagnostic show:

- severity/section, stable `id`, `code`, and server message;
- exact `objects` and measurements with server units;
- location/layer when non-null;
- a “focus” action that selects known object references and centers the overlay on the server location.

Do not infer a pass from an empty visible filter, recalculate measurements, suppress unknown codes, or turn a DRC error into a client-side `422`. Successful non-strict edits may add errors; show the operation's delta immediately and then refetch `/checks`.

### 4.7 Spatial and clearance inspection

The Inspect panel exposes the public query controls rather than a browser geometry engine:

- `/spatial`: visible or user-drawn integer world bbox, selected physical layers/kinds, and `include_geometry`; list exact object refs, bounds, layers, net IDs, and returned geometry.
- `/clearance`: point or line-only path probe, selected layers, width, required clearance, optional net ID, and explicit ignored object refs; show `legal`, required/actual clearance, overlap, nearest obstacle, witness points, and all collisions.
- candidate checker: exact staged trace/via/region objects and explicit ignore refs; show legality, collisions, diagnostics, and join/split delta.

Debounce viewport-driven spatial reads, cancel obsolete requests, and cap request frequency. Never drop returned collisions because they are offscreen. Arc proposals go to the candidate checker, as the clearance path contract is line-only.

### 4.8 Exports

Each export button first refreshes `/checks` for context, but the export endpoint—not the browser—decides whether output is manufacturable. Fetch the raw response as a Blob, honor the server `Content-Disposition` filename, use a temporary object URL for download, and revoke it after use.

- BOM: `GET /projects/{id}/export/bom.csv`.
- CPL: `GET /projects/{id}/export/cpl.csv`.
- Gerber + Excellon: `GET /projects/{id}/export/gerber.zip`.

A `422 SEMANTIC_INVALID` from export is shown with its fab diagnostics. The browser never builds, edits, reparses, or repackages manufacturing files.

---

## 5. Client state boundary

### 5.1 Ephemeral state

The following may live in React/Zustand and may optionally persist as browser preferences, but never enters project history unless a user explicitly commits a supported operation:

- current route/view, active panel/tab, split sizes, theme, filters, and sort order;
- pan, zoom, fit mode, visible layers, grid visibility/step, and cursor position;
- hover target, single/multi-selection, marquee, focused diagnostic, and open context menu;
- drag origin, pointer delta, snap preview, rotation preview, and ghost geometry;
- in-progress trace points/arcs, via draft, zone boundary, region rings/holes, and outline draft;
- inspector text before submit, invalid form text, `strict_drc` choice, and confirmation dialogs;
- spatial/clearance probe shapes and their last revision-scoped responses;
- pending serialized envelope, transport retry state, operation result toast, and conflict dialog;
- session-local undo descriptors/before-images;
- local author label/session ID and lease-renewal timer;
- local recent project IDs.

A preview may be visually approximate. It must be visibly styled as a draft and cannot be treated as proof of placement, clearance, connectivity, or manufacturability.

### 5.2 Persistent project state

Only public lifecycle calls and these operation-backed values persist:

- project creation and immutable asset creation through their already-declared lifecycle endpoints;
- project name;
- circuit parts, asset/package migrations, nets, endpoint membership, no-connects, and net classes;
- outline, stackup, rules, placements, and side/rotation;
- fab part metadata/profile;
- traces, vias, zone intents, and explicit conductive regions.

The TanStack Query cache contains copies of server projections, not client-owned project state. On a successful operation, do not patch that cache as if a browser reducer were authoritative; invalidate and refill it from the API.

---

## 6. Coherent reads and rendering

### 6.1 Revision barrier

Endpoints are not revision-pinned URLs, so publishing independently fetched projections can produce a mixed-revision screen during concurrent writes. Implement `loadRevisionBundle(projectId, resources)`:

1. Fetch `GET /projects/{id}` with `cache: no-store`; record head revision `N` and its quoted ETag.
2. Fetch the required JSON projections and SVG concurrently.
3. Require every JSON `revision` and each SVG root `data-project-id`/`data-revision` to equal the requested project and `N`.
4. Fetch the project head again and require it still equals `N`.
5. Only then publish the bundle. Otherwise discard all responses and retry a bounded number of times; after repeated churn, keep the last coherent bundle visible with a stale/read-only banner.

After a successful commit returning revision `N+1`, keep the draft overlay marked “committed, refreshing” until a coherent `N+1` bundle arrives. Never render an `N+1` panel over an `N` SVG. A response older than the minimum expected revision is discarded even if it arrives last.

`CandidateCheckResponse` and export bytes do not carry a revision in the frozen payload. Serialize them with the client's mutation queue, bracket the request with head reads, and discard/flag the result if the head changes. Long candidate/export sessions should hold the cooperative lease and pause the same browser session's commit queue.

### 6.2 Kernel SVG mounting

Fetch wiring and board SVG as text through the generated media path. Before mounting:

- parse with `DOMParser` and reject parser errors or a non-`svg` root;
- require exact expected project/revision attributes and a valid integer `viewBox`;
- reject `script`, `foreignObject`, iframe/object/embed nodes, event-handler attributes, external URLs, and CSS URL imports;
- sanitize with an SVG-specific allow-list that preserves kernel IDs, `data-*`, ARIA, paths, groups, text, and embedded fixed style;
- test that sanitization does not alter the stable IDs/data attributes used for selection.

Only verified output reaches the projection host. Event delegation reads kernel-provided IDs/data attributes; it does not rewrite SVG geometry. CSP should allow same-origin API/image/fetch data and the bundled app only, with no external scripts or fonts.

### 6.3 Overlay model

Place a transparent interactive SVG over the kernel SVG with the identical `viewBox` and CSS transform. Use it for:

- hover/selection outlines obtained from the rendered element's visual `getBBox()`;
- server diagnostic locations and measurement labels;
- server ratsnest airwires;
- server spatial bounds/geometry and clearance witness points;
- user-authored drag/route/via/zone/region/outline previews;
- candidate collisions and connectivity-delta annotations.

`getBBox()` is only a visual highlight aid. It must not feed DRC, spatial, clearance, trace endpoints, or persisted dimensions. A Canvas overlay is permitted only if profiling shows an SVG overlay cannot handle a large transient airwire/hover set; it must draw the same server DTO coordinates and remain non-authoritative.

### 6.4 Coordinate handling

`render/coordinates.ts` may perform only presentation transforms:

- invert the current CSS screen matrix to obtain SVG user coordinates;
- for board SVG, convert the documented SVG Y-down value to board Y-up (`world_y = -svg_y`);
- round an explicitly committed coordinate to an integer micrometre, optionally to the user's visible grid;
- preserve exact integer points supplied by forms/server DTOs.

It must not resolve footprint transforms, pad shapes, copper unions, arc flattening, distance, collision, containment, connectivity, or rules. Those results come from `/board`, `/spatial`, `/clearance`, `/copper/candidates/check`, `/checks`, and the refreshed SVG.

Layer toggles hide/show existing projection groups. Selection styling is an overlay or class applied outside the authoritative SVG style; it never edits the fetched projection or persists a render attribute.

---

## 7. Persistent gesture-to-operation mapping

All project-domain commits have exactly this generated wire shape; the client adds no editor metadata:

```json
{
  "op_id": "op_<crypto-generated-stable-id>",
  "author": "human:web:<session-id>",
  "expected_revision": 42,
  "strict_drc": false,
  "operations": []
}
```

`op_id` is generated once per intended commit, remains fixed across validation and byte-identical retry, and is scoped by the server to the project. `author` is the exact lease/audit label. `expected_revision` is the coherent base revision, not a value guessed from a locally incremented counter.

The builders are exhaustive over the generated discriminated union. A TypeScript `never` assertion makes generation fail at compile time if the operation union changes without an explicit UI decision.

### 7.1 Project, circuit, and net gestures

| UI gesture | Exact operation item |
|---|---|
| Commit project-name field | `{ "type":"set_project_name", "name":<Name> }` |
| Add part from exact asset/package form | `{ "type":"add_part", "part":<complete CircuitPart> }` |
| Commit reference/value edit | `{ "type":"update_part", "part_id", "reference", "value" }` |
| Confirm dependency-free part deletion | `{ "type":"remove_part", "part_id" }` |
| Change immutable part type/package variant | `{ "type":"migrate_part_asset", "part_id", "part_type":<AssetRef>, "package_variant_id" }` |
| Add net from name/class/endpoints form | `{ "type":"add_net", "net":<complete Net> }` |
| Rename net, change class, or add/remove pin endpoint | `{ "type":"update_net", "net":<complete replacement Net with same id> }` |
| Confirm dependency-free net deletion | `{ "type":"remove_net", "net_id" }` |
| Toggle explicit NC on a pin | `{ "type":"set_no_connect", "pin":<PinRef>, "present":true|false }` |
| Add net class | `{ "type":"add_net_class", "net_class":<complete NetClass> }` |
| Edit net-class dimensions/layer preferences | `{ "type":"update_net_class", "net_class":<complete replacement NetClass> }` |
| Remove unused net class | `{ "type":"remove_net_class", "net_class_id" }` |

Pin-to-net editing never emits an undocumented partial operation. The complete replacement net is built from the current `/nets` DTO plus the user's explicit endpoint change and is then validated by the server.

### 7.2 Board, placement, and fabrication gestures

| UI gesture | Exact operation item |
|---|---|
| Commit complete contour/cutout editor | `{ "type":"set_outline", "outline":<complete BoardOutline> }` |
| Commit complete layer stack editor | `{ "type":"set_stackup", "stackup":<complete Stackup> }` |
| Commit complete rule editor | `{ "type":"set_rules", "rules":<complete RuleSet> }` |
| Drop currently unplaced part | `{ "type":"place_part", "part_id", "position":{"x_um","y_um"}, "rotation_mdeg", "side":"F"|"B" }` |
| Drop an already placed part or commit X/Y fields | `{ "type":"move_part", "part_id", "position":{"x_um","y_um"} }` |
| Commit rotation handle/field/keyboard rotation | `{ "type":"rotate_part", "part_id", "rotation_mdeg" }` |
| Flip selected placement | `{ "type":"flip_part", "part_id", "side":"F"|"B" }` |
| Move placement back to unplaced list | `{ "type":"unplace_part", "part_id" }` |
| Commit LCSC/DNP/assembly offset fields | `{ "type":"set_fab_part", "fab_part":<complete FabPart> }` |
| Select the supported fabrication profile | `{ "type":"set_fab_profile", "profile":"jlcpcb" }` |

A multi-part drag batches multiple `move_part` items. A “place and orient” action may atomically batch `place_part` plus later supported items, but every item remains visible in the confirmation summary and ordinary envelope.

### 7.3 Copper gestures

| UI gesture | Exact operation item |
|---|---|
| Commit a new manually drawn trace | `{ "type":"add_trace", "trace":<complete Trace> }` |
| Commit trace path/width/layer/net changes | `{ "type":"update_trace", "trace":<complete replacement Trace with same id> }` |
| Delete trace | `{ "type":"remove_trace", "trace_id" }` |
| Commit new via | `{ "type":"add_via", "via":<complete Via> }` |
| Move/edit via | `{ "type":"update_via", "via":<complete replacement Via with same id> }` |
| Delete via | `{ "type":"remove_via", "via_id" }` |
| Commit manually drawn zone metadata boundary | `{ "type":"add_zone_intent", "zone_intent":<complete ZoneIntent> }` |
| Edit zone intent | `{ "type":"update_zone_intent", "zone_intent":<complete replacement ZoneIntent with same id> }` |
| Delete zone intent | `{ "type":"remove_zone_intent", "zone_intent_id" }` |
| Commit explicit conductive polygon rings/holes | `{ "type":"add_region", "region":<complete ConductiveRegion> }` |
| Edit explicit region | `{ "type":"update_region", "region":<complete replacement ConductiveRegion with same id> }` |
| Delete explicit region | `{ "type":"remove_region", "region_id" }` |

For add/update trace, via, or region, the complete copper object sent in `CandidateCheckRequest.candidates[]` is reused unchanged inside the later operation item. Updating an existing object places its exact object ref in `ignore_objects`. Candidate checking never creates copper. Zone intents are not candidate copper; validate their exact operation envelope through `/ops/validate`.

### 7.4 Deletes and dependencies

Remove operations do not cascade. The UI submits the single requested remove operation by default and presents any server-reported dependency failure. It must not silently delete nets, copper, placements, no-connects, or fab metadata.

A future “remove with dependencies” confirmation may submit an atomic ordered batch only when every operation is listed for the user and comes from the union above. The order must make each dependency removal valid before its owner removal. There is still no cascade endpoint or local reducer.

---

## 8. Mutation, concurrency, and retry protocol

### 8.1 Prepare and commit state machine

Implement one mutation service for every feature:

1. Require a coherent base bundle at revision `N` and no unresolved prior commit.
2. Convert form/draft values into one or more generated `Operation` items. Reject empty batches, unsafe/non-integer numeric text, and invalid local StableId syntax for immediate UX only.
3. Capture only the before-images needed to construct a possible compensating operation; do not clone the project into a client reducer.
4. Create one envelope with a new `op_id`, exact session `author`, `expected_revision:N`, current `strict_drc`, and deterministic item order.
5. Freeze both the typed value and serialized JSON body. The configured OpenAPI client body serializer must reuse those bytes for validation, commit, and uncertain-outcome retry.
6. For copper, run the candidate check first. For complex/destructive edits, POST the exact frozen envelope to `/ops/validate`; require `persisted:false`, `previous_revision:N`, and candidate revision `N+1`.
7. POST that same envelope to `/ops`. Validation is advisory: the commit remains authoritative and may still conflict.
8. On success require matching project/op IDs, `previous_revision:N`, `revision:N+1`, `persisted:true`, and one item result per operation. An exact replay may set `replayed:true` and return its original revision.
9. Invalidate all project projection/render/check queries, set minimum expected revision to the returned revision, and load a coherent bundle. Do not mutate authoritative cache entries optimistically.
10. Record a session undo descriptor only after the refreshed revision confirms the commit.

The visible preview remains ephemeral throughout. There is no direct SQLite call, project snapshot PUT, asset mutation, render-DOM mutation, or feature-specific write endpoint.

### 8.2 Transport uncertainty and idempotency

If the browser loses the response after sending `/ops`, the operation may have committed. Keep the exact serialized envelope and expose “Retry exact operation.” Automatic retry is allowed only under a bounded transport policy that reuses the same bytes and `op_id`; rebuilding the envelope, changing `expected_revision`, reordering operations, or generating a new ID is forbidden until the result is known.

An exact retry can safely return the original result because server idempotency lookup precedes revision/lease checks. After an `OP_ID_CONFLICT`, stop: it means the body associated with the key differs and is a client bug or collision. Never work around it by silently replacing the ID.

### 8.3 `409 REVISION_CONFLICT`

On a stale write:

1. Preserve the unsent form/draft and the rejected frozen envelope.
2. Cancel project requests and fetch a coherent current bundle using `error.current_revision` as the minimum revision.
3. Show a conflict dialog containing base/current revisions, intended operation items, and current values of affected object IDs when those values are available from public projections.
4. Offer only:
   - **Discard draft**;
   - **Keep draft read-only** for copy/inspection;
   - **Reapply to current revision**, which requires explicit user confirmation, rebuilds affected complete objects from current projections plus the user's intent, runs validation again, and uses a new `op_id`/current `expected_revision`.

Never auto-rebase geometry, auto-change only the revision on the old body, or resubmit under the old `op_id`. If an affected object disappeared or its invariant changed, disable reapply and require manual editing.

### 8.4 Other rejects

- `LEASE_CONFLICT`: preserve the draft, fetch lease state, stop writes, and offer wait/refresh/cancel. There is no force-acquire action.
- `SCHEMA_INVALID`: retain the draft, map its JSON Pointer to a form control, and expose the exact server message. A schema failure from a builder covered by TypeScript tests is also logged as a client defect.
- `SEMANTIC_INVALID`: retain the draft and show all diagnostics/objects/locations. Do not partially apply a batch or rewrite it heuristically.
- Strict-DRC rejection: keep the user's strict setting visible; the user may explicitly choose non-strict and create a new envelope, never mutate/retry the rejected one under the same ID.
- `404`: leave editor state intact but mark the project unavailable.

### 8.5 Multiple tabs and mutation serialization

Use one in-page FIFO mutation queue per project. A second tab is an independent client and is governed by revision/lease conflicts; do not use BroadcastChannel as a substitute for server concurrency. BroadcastChannel may only prompt another tab to refetch after a known local success.

A session author is `human:web:<random-stable-session-id>`, stored in `sessionStorage`, so two tabs do not accidentally share lease ownership. A user-editable human label may be shown separately, but the actual author sent on the wire must remain within the contract's length and be displayed in the lease UI.

---

## 9. Leases for long edits

Leases are transient cooperative state, not authorization and not project history. Use them for multi-step route editing, region/outline authoring, large multi-placement drags, and an export session that must not race another author. Do not acquire a lease merely to pan, select, inspect, or edit a short scalar field.

Protocol, using only generated contract fields:

1. On entering a long-edit tool, `POST /projects/{id}/lease` with `{ "author": <exact session author> }`.
2. If acquired, retain the returned `LeaseState`. Renew with the same POST sufficiently before a non-null returned expiry according to the approved lease-time semantics; do not invent a request TTL.
3. Use the identical author in every operation envelope while leased.
4. On commit, cancel, tool exit, or project navigation, `DELETE /projects/{id}/lease?author=<encoded author>`.
5. On unload, release best-effort only; correctness relies on server expiry, not `beforeunload` delivery.
6. Poll `GET /projects/{id}/lease` while waiting on another owner. A `204` means no active lease.

If renewal fails, stop the commit queue and preserve the draft. An already admitted server transaction follows server lease semantics; the browser does not second-guess it. Selection/viewport state remains usable in read-only mode.

---

## 10. Undo as compensation

There is no `undo` operation and history is never rewritten. Undo creates a new ordinary envelope at the current revision with a new `op_id`, the same author/lease rules, validation, and a compensating operation. The original envelope remains visible in `/history`.

Capture minimal before-images from the coherent base bundle before a local commit. Build compensation as follows:

| Forward operation | Compensating operation(s) |
|---|---|
| `set_project_name` | `set_project_name` with old name |
| `add_part` | `remove_part` |
| `update_part` | `update_part` with old reference/value |
| `remove_part` | `add_part` with old complete part, then `set_fab_part` with old complete fab record when non-default restoration is needed |
| `migrate_part_asset` | `migrate_part_asset` with old `AssetRef` and package variant |
| `add_net` / `add_net_class` | corresponding remove by ID |
| `update_net` / `update_net_class` | corresponding update with old complete object |
| `remove_net` / `remove_net_class` | corresponding add with old complete object |
| `set_no_connect` | `set_no_connect` with previous membership boolean |
| `set_outline` / `set_stackup` | same setter with old complete value |
| `set_rules` | `set_rules` with old complete value, only if old rules were non-null |
| `place_part` | `unplace_part` |
| `move_part` | `move_part` with old position |
| `rotate_part` | `rotate_part` with old rotation |
| `flip_part` | `flip_part` with old side |
| `unplace_part` | `place_part` with old complete placement fields |
| `set_fab_part` | `set_fab_part` with old complete record |
| `set_fab_profile` | same setter with old profile when materially different (v1 currently has only `jlcpcb`) |
| any `add_trace`/`add_via`/`add_zone_intent`/`add_region` | corresponding remove by ID |
| any copper `update_*` | corresponding update with old complete object |
| any copper `remove_*` | corresponding add with old complete object |

For an atomic multi-item action, build the explicit inverse of each item and submit inverse groups in reverse forward order so dependencies are restored safely. This is an action-specific compensation recipe, not local replay of the reducer.

Undo is enabled only when:

- the complete before-image and a representable inverse exist;
- the current coherent head is the revision produced by the top local undo descriptor;
- no operation outcome is unresolved.

The frozen union cannot restore `board.rules` from a non-null value to `null`; therefore the first `set_rules` from null is explicitly marked “not undoable” rather than using a hidden snapshot restore. A failed compensating batch is handled like any other `422`/`409`. Undo descriptors are session-local and are not reconstructed from history after reload because history does not contain all before-images.

---

## 11. Test plan

### 11.1 Generated-contract and static gates

- Run API generation with outbound HTTP disabled; all canonical schema URLs must resolve from `spec/v1/schemas`.
- Regenerate to a temporary file and require byte identity with committed `src/api/generated/v1.ts`.
- Compile an exhaustive operation-builder/compensation switch against the generated discriminated union.
- Ban direct `fetch` outside `src/api/`, imports of generated internals outside the API/operation boundary, `any`, floating geometry payloads, and mutations of TanStack project data.
- Build with all strict TypeScript flags and ESLint warnings treated as errors.
- Inspect the production manifest to ensure no test fixture, temporary bundled spec, source schema copy, localhost API literal, or source project snapshot is shipped.

### 11.2 Unit tests

Use table-driven Vitest tests for:

- every operation builder in §7, including exact discriminator and payload keys;
- valid StableId/op-ID generation and fixed-ID reuse on retry;
- safe-integer µm/mdeg parsing, display formatting, grid rounding, and rejection of decimal/overflow payloads;
- screen↔SVG↔board presentation transforms, including Y inversion and non-unit CSS scale;
- error classification for all `404`/`409`/`422` codes and malformed protocol responses;
- exact frozen-envelope serialization and byte-identical retry;
- inverse recipes, reverse order for batches, and explicitly non-representable undo;
- revision-bundle acceptance/retry/discard behavior;
- lease renewal/release state transitions with a fake clock;
- `Content-Disposition` filename parsing, Blob URL creation, and revocation;
- SVG contract verification: wrong project/revision, invalid viewBox, scripts, external URL, event attribute, and parser error are rejected.

These tests validate client mechanics only. They must not contain expected DRC distances, footprint transforms, connectivity, zone fill, or export semantics.

### 11.3 Component tests with mocked API

MSW handlers return schema-shaped fixtures and record requests. Required React Testing Library cases:

1. App shell loads a coherent revision and refuses to combine mismatched snapshot/panel/SVG revisions.
2. Wiring and board SVG hosts retain stable IDs/data attributes after sanitization; hover/selection changes only ephemeral state.
3. Parts/net forms emit the exact operations in §7 and do not call any other write route.
4. Clicking a pin changes endpoint membership through a complete `update_net`, not an invented partial op.
5. Drag preview sends no `/ops` request before commit; on drop it sends one expected placement operation.
6. A copper candidate object recorded by MSW is byte-for-byte structurally equal to the object nested in the subsequent add/update operation.
7. Zone intent UI never labels intent as conductive and exposes no fill/pour action.
8. Spatial and clearance results—including zero clearance with `overlap:false`—are displayed exactly without client recomputation.
9. Checks filters never change the section status; diagnostic focus selects server objects/location.
10. CSV/ZIP buttons request exact export endpoints, preserve bytes/name, and surface export `422` diagnostics.
11. `REVISION_CONFLICT` preserves the draft, refetches, and does not submit again until explicit reapply; reapply gets a new op ID/current revision.
12. `OP_ID_CONFLICT` stops retry; `LEASE_CONFLICT` enters read-only mode; `SCHEMA_INVALID` maps a pointer; `SEMANTIC_INVALID` renders diagnostics.
13. A lost-response retry uses the identical serialized envelope and same op ID.
14. Successful commit waits for the returned revision's coherent projections instead of patching the cached project.
15. Undo submits a new compensating envelope and never removes/rewrites history.
16. Pan, zoom, layer visibility, hover, selection, filters, probes, and cancelled drafts produce zero persistent requests.
17. Keyboard-only users can perform the same placement/property commits and dismiss/recover conflict dialogs with correct focus.

Use generated wire aliases in fixtures; do not maintain independent mock DTO interfaces.

### 11.4 Real end-to-end proof: UI envelope equals curl envelope

`e2e/editor-op-is-curl.spec.ts` is the mandatory no-hidden-path proof and uses a real browser plus real Axum/rusqlite server:

1. `real-stack.ts` chooses loopback ports, creates a temporary SQLite path, starts `okpcb-api` with `OKPCB_DB`/`OKPCB_BIND`, starts Vite with its proxy pointed at that origin, waits for readiness, and always tears both down.
2. Through public HTTP only, create one minimal immutable footprint and part type with real digests, then create projects A and B. Apply equivalent public `add_part` + `place_part` setup envelopes so both reach the same revision and contain the same stable part ID/placement. Never seed SQLite or load a snapshot.
3. Open project A's Board view. Drag that rendered placement to an exact grid point (also assert the inspector's integer X/Y), and capture the raw body of the single `POST /api/v1/projects/A/ops` request.
4. Assert the body is a valid generated `OperationEnvelope` containing exactly one `move_part`, the coherent expected revision, the displayed author/strict flag, and no UI-only keys. Confirm no persistent request happened before pointer-up/confirmation.
5. Write those exact captured bytes to a temporary file. Invoke real `curl` with `--data-binary @file` and `Content-Type: application/json` against project B's ordinary `/ops` endpoint—no JSON reconstruction and no changed `op_id` or revision. Idempotency keys are project-scoped, so this is valid.
6. Require both commits to return success. Fetch `/board` and `/history` for A and B; compare the moved placement and stored envelope exactly (excluding only route-scoped project IDs in response wrappers). Both projects must advance one revision and show the same operation item.
7. Restart Axum from the same temporary database and verify the two board projections still agree.

This test proves that the browser gesture produces an ordinary public envelope accepted unchanged by curl. It must run with request mocking disabled, one Playwright worker, zero retries, and trace/network artifacts retained on failure.

### 11.5 IMIX browser integration

Use the Phase 7 de novo harness to create IMIX through public API calls, then open that project in the editor and assert:

- the 58-part wiring/board projections load at one coherent revision;
- Parts/Nets/Checks panels show the same counts/statuses as their endpoints;
- layer toggling, selection, spatial query, clearance probe, and one cancelled route draft do not mutate history;
- the UI remains responsive enough to complete selection/pan/probe actions under a documented CI observation timeout;
- BOM/CPL/Gerber downloads match the raw server bytes captured directly from those endpoints.

Do not make wall-clock performance a correctness contract. Record SVG byte size, object count, initial coherent-load time, and interaction timings as regression observations, and investigate material regressions.

---

## 12. Worker execution order

### Stage 0 — Baseline and codegen probe

- Run all Phase 1–7 acceptance tests.
- Audit OpenAPI path/query/error/media metadata and land any separately approved binding-only repair.
- Prove full offline generation with no casts or handwritten endpoints.

**Exit:** generated paths represent every UI endpoint, including queries, raw media, leases, and structured errors.

### Stage 1 — Web scaffold and generated client

- Add pinned Node/pnpm/Vite/React/TypeScript setup, lint/format/test configs, dev/preview proxy, codegen/check scripts, and generated client.
- Add protocol-error and media/download handling.

**Exit:** an empty shell builds; generated drift fails CI; JSON/SVG/CSV/ZIP fixture calls type-check.

### Stage 2 — Coherent read-only editor

- Implement project creation/opening, app shell, revision barrier, Query keys, wiring/board SVG hosts, layer controls, and Parts/Nets/Checks read panels.
- Implement strict SVG verification/sanitization and selection overlay.

**Exit:** all mandatory screens render a coherent mocked and real project without any mutation path.

### Stage 3 — Forms and operation pipeline

- Implement exhaustive operation builders and integer fields.
- Add project/circuit/net/class/outline/stackup/rule/placement/fab forms.
- Add frozen-envelope validate/commit/retry state machine and projection invalidation.

**Exit:** component tests record exact envelopes for every non-copper operation; no cache reducer exists.

### Stage 4 — Board editing and kernel probes

- Implement manual drag/route/via/zone/region/outline drafts.
- Integrate spatial, clearance, candidate checker, generic dry-run, ratsnest, and diagnostic overlays.
- Reuse exact checked copper candidate objects in operation payloads.

**Exit:** previews are visibly ephemeral; all legality/measurements come from kernel endpoints; no autorouter/fill code exists.

### Stage 5 — Concurrency, lease, undo, and exports

- Implement explicit revision conflict flow, unknown-outcome exact retries, lease sessions, session-local compensation, and raw downloads.
- Exercise two tabs/authors and lease expiry with deterministic tests.

**Exit:** stale/lease/idempotency/422 cases preserve drafts and never silently rebase; undo appears as a new history envelope.

### Stage 6 — Real E2E, IMIX, accessibility, and CI

- Land the curl-equivalence Playwright test and IMIX browser integration.
- Complete keyboard/focus/ARIA tests, production build audit, and Phase 8 workflow.

**Exit:** the exact acceptance chain below is green from a clean checkout with no flaky retries or ignored tests.

---

## 13. Acceptance criteria

Phase 8 is complete only when:

1. Every Phase 1–7 acceptance gate remains green; Phase 8 changes no kernel geometry, reducer, DRC, connectivity, or export semantic.
2. The OpenAPI client is reproducibly generated offline from `spec/v1/openapi.yaml` plus its checked-in schema references, and CI detects any drift.
3. No endpoint, query parameter, operation DTO, read DTO, error DTO, or media response is independently typed in the UI.
4. Wiring, board, parts, nets, checks, spatial, clearance, candidate, and export UX maps to the exact public endpoints in §4.
5. Every persistent project edit is one of the exact operation items in §7 inside the ordinary public envelope; there is no editor write route or direct database path.
6. Project creation/leases remain explicit lifecycle calls; selection, viewport, hover, probes, previews, and local preferences never enter project history.
7. JSON panels and SVG shown together are revision-coherent; stale late responses and revisionless candidate/export races are detected.
8. The browser never recomputes authoritative footprint geometry, collisions, clearance, connectivity, checks, region fill, or manufacturing output.
9. Kernel SVG is verified/sanitized, displayed without changing its geometry, and augmented only by non-authoritative overlays.
10. All committed coordinates/angles are safe integers in µm/mdeg and use exact generated wire field names.
11. `409 REVISION_CONFLICT` causes refetch plus an explicit discard/reapply decision; no automatic rebase occurs.
12. Idempotent retry reuses byte-identical body/op ID; `OP_ID_CONFLICT` stops; lease conflicts preserve drafts/read-only state.
13. `422 SCHEMA_INVALID` and `SEMANTIC_INVALID` are visibly distinct and preserve server path/message/diagnostics.
14. Long edit sessions acquire/renew/release the optional project lease with the same author used by operation envelopes.
15. Undo is a new compensating operation and never rewrites history; non-representable compensation is clearly disabled.
16. Zone intent remains nonconductive, conductive regions are explicit, and no autorouter or automatic fill/pour exists.
17. BOM/CPL/Gerber buttons download unmodified endpoint bytes with the server filename and expose export diagnostics.
18. Vitest component tests cover all operation mappings, state boundary, rendering, errors, conflicts, retry, lease, undo, probes, and downloads.
19. The real Playwright test proves one placement gesture's exact captured envelope is accepted unchanged by curl against a second equivalent project.
20. The Phase 7 IMIX project is usable in both views and all panels without hidden state or a special-case code path.
21. Core edit workflows have keyboard alternatives, deterministic focus behavior, and named accessible controls.
22. `pnpm build` is deterministic from the lockfile and emits only the reviewed static client; all CI jobs run with zero ignored/flaky tests.

---

## 14. Exact acceptance command chain

Run from repository root. The implementation pins the exact Node and pnpm patch versions in `web/.node-version` and `web/package.json`; the first checks make version drift explicit.

```sh
set -eu

cargo fmt --all -- --check

cargo clippy \
  --locked \
  --workspace \
  --all-targets \
  --all-features \
  -- \
  -D warnings

cargo test \
  --locked \
  --workspace \
  --all-targets \
  --all-features

cargo test \
  --locked \
  --workspace \
  --doc

cargo test \
  --locked \
  -p okpcb-api \
  --test imix_de_novo \
  -- \
  --nocapture

test "$(node --version)" = "v$(cat web/.node-version)"
corepack enable

test "$(pnpm --version)" = "$(node -p \"require('./web/package.json').packageManager.split('@').at(-1)\")"

pnpm --dir web install --frozen-lockfile
pnpm --dir web api:check
pnpm --dir web format:check
pnpm --dir web lint
pnpm --dir web typecheck
pnpm --dir web test:unit
pnpm --dir web build
pnpm --dir web exec playwright install chromium
pnpm --dir web test:e2e
```

On the Ubuntu CI runner, install browser system dependencies before E2E with:

```sh
pnpm --dir web exec playwright install --with-deps chromium
```

`test:e2e` owns temporary directories/ports and starts the real stack; it must fail if `curl` is unavailable, if either child exits early, if teardown leaves a process behind, or if the API writes outside its temporary root.

For the local development loop, use two terminals from repository root:

```sh
OKPCB_DB=/tmp/okpcb-phase8-dev.sqlite \
OKPCB_BIND=127.0.0.1:8080 \
  cargo run --locked -p okpcb-api
```

```sh
OKPCB_API_ORIGIN=http://127.0.0.1:8080 \
  pnpm --dir web dev --host 127.0.0.1 --port 5173 --strictPort
```

Then open `http://127.0.0.1:5173/projects/new`. The browser uses `/api/v1`; Vite alone knows the proxied Axum origin.

---

## 15. CI workflow

`.github/workflows/phase8.yml` runs on push and pull request and must not replace earlier phase workflows. Use pinned Rust from `rust-toolchain.toml`, Node from `web/.node-version`, pnpm from `packageManager`, Cargo/pnpm/Playwright caches keyed by lockfiles, and these jobs:

1. **rust-regression:** fmt, clippy, workspace/doc tests, and Phase 7 IMIX de novo test.
2. **web-contract-unit:** frozen pnpm install, offline `api:check`, format, lint, typecheck, Vitest with coverage, and production build audit.
3. **web-e2e:** build the API/client, install only Chromium plus required system packages, run Playwright with one worker/zero retries against a temp DB, and run the curl-equivalence + IMIX cases.

Upload `web/dist` only on success. Always upload Vitest coverage and, on E2E failure, Playwright trace, screenshot, captured request body, API/Vite logs, and the bounded temporary project metadata needed to reproduce—never the SQLite database or user secrets. Cancel superseded workflow runs, but never mark a failed/timeout browser test as allowed failure.

---

## 16. Manual release sanity check

Against a fresh de novo IMIX project:

1. Inspect browser Network requests while renaming a part, moving/rotating it, editing a net, routing a trace, and undoing one action. Each persistent transition must be one `/ops` envelope and appear in `/history`.
2. Open a second author/session, hold a lease during a region draft, and verify the first session becomes read-only without losing its draft.
3. Create a stale revision with curl, attempt a UI edit, and confirm the explicit conflict flow; inspect that reapply uses a new op ID/current revision.
4. Compare selected part/net/check values with direct endpoint responses and verify all visible resources show one revision.
5. Probe a known tight clearance and confirm the UI displays the exact server witness/measurement without a client-computed substitute.
6. Download BOM, CPL, and Gerber ZIP from UI and direct curl; require byte-identical files.
7. Reload/restart the server and confirm all persistent edits remain while viewport, hover, selection, and unfinished drafts do not.
8. Complete the same core edit with keyboard-only navigation and inspect focus/error announcements.

Any project mutation absent from the Network/history record, any geometry/check value available only visually, or any client correction that the public API rejects keeps Phase 8 incomplete.

---

## 17. Risks and mitigations

| Risk | Mitigation |
|---|---|
| OpenAPI lacks parameters/errors needed by codegen | Blocking §1 probe and separately reviewed binding-only repair; no handwritten fallback |
| Canonical external refs make generation depend on the network | Exact offline URL-prefix resolver, network denial, source digest, byte drift check |
| Generated TypeScript gives false runtime confidence | Protocol/media checks, safe-integer guards, schema-shaped fixtures, real API E2E; server remains validator |
| Browser grows a second project/domain model | TanStack Query owns projection copies; Zustand is ephemeral-only; lint architecture boundaries and no cache reducer |
| Mixed-revision panels/SVG mislead the user | Double-read coherent bundle, root SVG revision checks, minimum expected revision, stale response discard |
| Revisionless candidate/export response races a write | Serialize own mutations, bracket with head reads, hold cooperative lease for long work, discard changed-head result |
| Lost commit response creates duplicate intent | Freeze serialized envelope and retry only byte-identically with same idempotency key |
| Automatic conflict rebase corrupts a complete replacement object | Preserve draft, refetch, explicit user reapply, new operation ID, validate again |
| Lease expires during a long drawing session | Renew from returned lease state, stop writes on renewal failure, preserve draft, rely on server expiry for cleanup |
| Undo implies history rewind or cannot restore prior null rules | New compensating envelope only; retain before-images; disable non-representable inverse explicitly |
| Inline SVG enables script/URL injection | Kernel escaping/no-external-resource contract plus parser, strict element/attribute/URL verification, SVG sanitizer, CSP tests |
| SVG DOM bounds are mistaken for PCB geometry | `getBBox` only for highlighting; all legality/measurement comes from query/check endpoints |
| Pointer transforms introduce float payloads | Use float only in screen transform, then explicit integer/grid commit; safe-integer tests and integer form controls |
| Candidate preview diverges from committed copper | Reuse the exact candidate DTO unchanged in add/update operation and test equality |
| Zone UI accidentally becomes an automatic fill engine | Separate nonconductive intent styling, explicit manual region tool, no fill action/dependency, regression test |
| No asset-list endpoint tempts a private catalog route | Exact asset identity entry + versioned public GET; asset authoring/search remains out of scope |
| Large IMIX SVG/check payload causes UI stalls | Abort/debounce reads, memoized panels, virtualized lists, optional presentation-only Canvas overlay after profiling; record observations |
| Export code alters bytes or loses filename | Blob response, exact byte tests against curl, Content-Disposition handling, no CSV/ZIP parser/rewriter |
| E2E passes through mocks or direct DB seeding | Dedicated real-stack test, public lifecycle/ops seeding only, request log, mocks disabled, restart verification |
| Drag E2E is pixel/flaky | Fixed viewport/grid, stable SVG data IDs, exact inspector assertion, one worker, zero retries; fix instability rather than retry |
| Local-only API causes CORS/deployment drift | Same-origin `/api/v1` and Vite/reverse proxy; no Phase 8 CORS or auth invention |
| Accessible alternative lags pointer tools | Shared operation builders for pointer and form/keyboard inputs; component tests for focus and keyboard parity |

---

## 18. Planning note

This document is an implementation plan only. Writing it does not implement the browser, alter frozen contracts, or authorize a hidden UI mutation/geometry path. Any prerequisite contract repair identified by §1 must be reviewed and proven independently before browser code depends on it.
