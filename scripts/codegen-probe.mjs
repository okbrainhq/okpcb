#!/usr/bin/env node
// Offline OpenAPI -> TypeScript generation probe for the OKPCB v1 API.
//
// This is the Phase 8 code-generation readiness gate: it proves that
// `spec/v1/openapi.yaml` carries enough binding metadata (path parameters,
// query parameters, media types, status codes, headers, operationIds) for
// `openapi-typescript` to express the real API with no casts or handwritten
// endpoint types.
//
// Offline guarantee:
//   * Only the exact `https://okpcb.dev/spec/v1/schemas/<file>` prefix is
//     rewritten to a checked-in local file. All other references are denied:
//     the resolver refuses path traversal, undeclared files, and any `$ref`
//     that still resolves to an http(s) URL after the rewrite. No network
//     access is used.
//
// Usage:
//   node scripts/codegen-probe.mjs            # generate to a temp file + verify
//   node scripts/codegen-probe.mjs --out PATH # also write the .ts to PATH
//
// Exit code 0 = generation succeeded offline and the output contains a typed
// entry for every declared path and operation (no handwritten endpoints).

import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import openapiTS, { astToString } from 'openapi-typescript';
import { parse as parseYaml } from 'yaml';

const ROOT = resolve(fileURLToPath(new URL('..', import.meta.url)));
const SPEC_DIR = join(ROOT, 'spec', 'v1');
const SCHEMAS_DIR = join(SPEC_DIR, 'schemas');
const OPENAPI_PATH = join(SPEC_DIR, 'openapi.yaml');
const PREFIX = 'https://okpcb.dev/spec/v1/schemas/';

const REF_RE = /https:\/\/okpcb\.dev\/spec\/v1\/schemas\/([A-Za-z0-9._-]+\.schema\.json)/g;
const HTTP_METHODS = new Set(['get', 'post', 'put', 'delete', 'patch', 'options', 'head', 'trace']);

function fail(msg) {
  console.error(`codegen-probe: ${msg}`);
  process.exit(1);
}

function refsOf(text) {
  const out = new Set();
  for (const m of text.matchAll(REF_RE)) out.add(m[1]);
  return out;
}

// --- 1. Transitive closure of referenced schema files -----------------------
const openapiText = readFileSync(OPENAPI_PATH, 'utf8');
const closure = new Set();
const queue = [...refsOf(openapiText)];
while (queue.length > 0) {
  const f = queue.pop();
  if (closure.has(f)) continue;
  closure.add(f);
  const text = readFileSync(join(SCHEMAS_DIR, f), 'utf8'); // throws if undeclared
  for (const r of refsOf(text)) {
    if (!closure.has(r)) queue.push(r);
  }
}

// --- 2. Source digest (openapi.yaml + transitively referenced schemas, in
// sorted canonical path order). ----------------------------------------------
const digest = createHash('sha256');
digest.update('openapi.yaml\0');
digest.update(openapiText);
digest.update('\0');
for (const f of [...closure].sort()) {
  digest.update(f);
  digest.update('\0');
  digest.update(readFileSync(join(SCHEMAS_DIR, f)));
  digest.update('\0');
}
const sourceDigest = digest.digest('hex');

// --- 3. Bundle into a temp dir, rewriting ONLY the canonical prefix ---------
const tmp = mkdtempSync(join(tmpdir(), 'okpcb-codegen-'));
try {
  const tmpSchemas = join(tmp, 'schemas');
  mkdirSync(tmpSchemas, { recursive: true });

  const rewrittenOpenapi = openapiText.split(PREFIX).join('./schemas/');
  writeFileSync(join(tmp, 'openapi.yaml'), rewrittenOpenapi);

  for (const f of closure) {
    const text = readFileSync(join(SCHEMAS_DIR, f), 'utf8');
    writeFileSync(join(tmpSchemas, f), text.split(PREFIX).join('./'));
  }

  // Deny any reference that still points at the canonical host or any other
  // http(s) URL after the rewrite (metadata `$schema`/`$id` are fine — only
  // `$ref` values are checked).
  const assertNoHttpRefs = (text, label) => {
    for (const m of text.matchAll(/"\$ref"\s*:\s*"([^"]+)"/g)) {
      const ref = m[1];
      if (ref.startsWith('http://') || ref.startsWith('https://')) {
        fail(`unresolved network $ref in ${label}: ${ref}`);
      }
    }
  };
  assertNoHttpRefs(rewrittenOpenapi, 'openapi.yaml');
  for (const f of closure) {
    assertNoHttpRefs(readFileSync(join(tmpSchemas, f), 'utf8'), f);
  }

  // --- 4. Generate TypeScript offline --------------------------------------
  const ast = await openapiTS(new URL(`file://${join(tmp, 'openapi.yaml')}`), {
    cwd: tmp,
  });
  const contents = astToString(ast);

  // --- 5. Verify: a typed entry exists for every declared path + operation --
  const doc = parseYaml(rewrittenOpenapi);
  const declaredPaths = [];
  const declaredOps = [];
  for (const [path, methods] of Object.entries(doc.paths ?? {})) {
    for (const [method, op] of Object.entries(methods)) {
      if (!HTTP_METHODS.has(method)) continue;
      declaredPaths.push(path);
      if (op && typeof op.operationId === 'string') declaredOps.push(op.operationId);
    }
  }
  if (declaredOps.length === 0) fail('no operationIds found in spec; add operationId to every path');

  for (const p of declaredPaths) {
    if (!contents.includes(`"${p}"`)) {
      fail(`generated output is missing a typed path entry: ${p}`);
    }
  }
  for (const id of declaredOps) {
    if (!contents.includes(`${id}: {`)) {
      fail(`generated output is missing a typed operation: ${id}`);
    }
  }

  // --- 6. Emit result ------------------------------------------------------
  const header = [
    '/**',
    ' * Generated offline from spec/v1/openapi.yaml by scripts/codegen-probe.mjs.',
    ` * Source digest (openapi.yaml + transitively referenced schemas): sha256 ${sourceDigest}`,
    ' * Do not edit by hand.',
    ' */',
    '',
  ].join('\n');
  const outPath = process.argv.includes('--out')
    ? resolve(process.argv[process.argv.indexOf('--out') + 1])
    : join(tmp, 'v1.ts');
  writeFileSync(outPath, header + contents);

  console.log('codegen-probe: OK');
  console.log(`  source digest: sha256 ${sourceDigest}`);
  console.log(`  referenced schemas: ${closure.size}`);
  console.log(`  typed paths: ${new Set(declaredPaths).size}`);
  console.log(`  typed operations: ${declaredOps.length}`);
  console.log(`  output: ${outPath}`);
} finally {
  if (process.argv.includes('--out')) rmSync(tmp, { recursive: true, force: true });
}
