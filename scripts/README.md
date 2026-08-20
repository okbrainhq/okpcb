# OKPCB codegen probe

Offline OpenAPI → TypeScript generation probe for the OKPCB **v1** API.

This is the Phase 8 code-generation readiness gate. It proves that
`spec/v1/openapi.yaml` carries enough binding metadata (path parameters, query
parameters, media types, status codes, headers, and `operationId`s) for
[`openapi-typescript`](https://openapi-ts.dev/) to express the real API with
**no casts and no handwritten endpoint types**.

## Usage

```sh
# install the pinned toolchain (node + npm)
npm install

# generate to a temporary file and verify every declared endpoint is typed
node codegen-probe.mjs

# also emit the generated contract to a specific path
node codegen-probe.mjs --out ../web/src/api/generated/v1.ts
```

Exit code `0` means generation succeeded **offline** and the output contains a
typed entry for every declared path and operation.

## Offline guarantee

- Only the exact `https://okpcb.dev/spec/v1/schemas/<file>` prefix is rewritten
  to the checked-in `spec/v1/schemas/` directory.
- The resolver rejects path traversal, undeclared files, and any `$ref` that
  still resolves to an `http(s)` URL after the rewrite. No network access is
  used.

## Determinism

The emitted header records a SHA-256 digest over `openapi.yaml` plus the
transitively referenced schemas in sorted canonical path order. Generation is
deterministic for a fixed spec and pinned `openapi-typescript` version, so the
output can be byte-compared (the Phase 8 `api:check` pattern).

## Dependency policy

`package.json` pins `openapi-typescript` and `yaml` to exact versions. This
directory is intentionally self-contained and does **not** constitute the
Phase 8 `web/` application.
