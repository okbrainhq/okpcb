#!/usr/bin/env node
// Offline OpenAPI -> TypeScript generation for the OKPCB v1 API.
//
// Deterministic, network-free codegen from `spec/v1/openapi.yaml` plus its
// transitively referenced checked-in schemas. Mirrors the root
// `scripts/codegen-probe.mjs` resolver: only the exact canonical
// `https://okpcb.dev/spec/v1/schemas/<file>` prefix is rewritten to local
// files, and every other network `$ref` is denied.
//
// Usage:
//   pnpm api:generate   # rewrite src/api/generated/v1.ts
//   pnpm api:check      # regenerate + byte-compare (drift gate)

import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import openapiTS, { astToString } from 'openapi-typescript';
import { parse as parseYaml } from 'yaml';

// web/scripts -> repo root (two levels up).
const ROOT = resolve(fileURLToPath(new URL('../..', import.meta.url)));
const SPEC_DIR = join(ROOT, 'spec', 'v1');
const SCHEMAS_DIR = join(SPEC_DIR, 'schemas');
const OPENAPI_PATH = join(SPEC_DIR, 'openapi.yaml');
const OUTPUT_PATH = resolve(fileURLToPath(new URL('../src/api/generated/v1.ts', import.meta.url)));
const PREFIX = 'https://okpcb.dev/spec/v1/schemas/';

const REF_RE = /https:\/\/okpcb\.dev\/spec\/v1\/schemas\/([A-Za-z0-9._-]+\.schema\.json)/g;
const HTTP_METHODS = new Set(['get', 'post', 'put', 'delete', 'patch', 'options', 'head', 'trace']);

function fail(msg) {
  console.error(`generate-api: ${msg}`);
  process.exit(1);
}

function refsOf(text) {
  const out = new Set();
  for (const m of text.matchAll(REF_RE)) out.add(m[1]);
  return out;
}

/**
 * Generate the TypeScript client offline. Returns the final file contents and
 * the SHA-256 source digest. Throws on unresolved/network references or any
 * missing typed path/operation.
 */
export async function generate() {
  // --- 1. Transitive closure of referenced schema files --------------------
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

  // --- 2. Source digest (openapi.yaml + transitively referenced schemas) ---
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

  // --- 3. Bundle into a temp dir, rewriting ONLY the canonical prefix ------
  const tmp = mkdtempSync(join(tmpdir(), 'okpcb-web-codegen-'));
  try {
    const tmpSchemas = join(tmp, 'schemas');
    mkdirSync(tmpSchemas, { recursive: true });

    const rewrittenOpenapi = openapiText.split(PREFIX).join('./schemas/');
    writeFileSync(join(tmp, 'openapi.yaml'), rewrittenOpenapi);

    for (const f of closure) {
      const text = readFileSync(join(SCHEMAS_DIR, f), 'utf8');
      writeFileSync(join(tmpSchemas, f), text.split(PREFIX).join('./'));
    }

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

    // --- 4. Generate TypeScript offline ------------------------------------
    const ast = await openapiTS(new URL(`file://${join(tmp, 'openapi.yaml')}`), {
      cwd: tmp,
    });
    const contents = astToString(ast);

    // --- 5. Verify every declared path + operation is typed ----------------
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
    if (declaredOps.length === 0) fail('no operationIds found in spec');

    for (const p of declaredPaths) {
      if (!contents.includes(`"${p}"`)) fail(`generated output missing typed path: ${p}`);
    }
    for (const id of declaredOps) {
      if (!contents.includes(`${id}: {`)) fail(`generated output missing typed operation: ${id}`);
    }

    // --- 6. Assemble header + contents -------------------------------------
    const header = [
      '/**',
      ' * Generated offline from spec/v1/openapi.yaml by scripts/generate-api.mjs.',
      ` * Source digest (openapi.yaml + transitively referenced schemas): sha256 ${sourceDigest}`,
      ' * Do not edit by hand.',
      ' */',
      '',
    ].join('\n');

    return { contents: header + contents, sourceDigest, closureCount: closure.size };
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}

async function main() {
  const { contents, sourceDigest, closureCount } = await generate();
  mkdirSync(dirname(OUTPUT_PATH), { recursive: true });
  writeFileSync(OUTPUT_PATH, contents);
  console.log('generate-api: OK');
  console.log(`  source digest: sha256 ${sourceDigest}`);
  console.log(`  referenced schemas: ${closureCount}`);
  console.log(`  output: ${OUTPUT_PATH}`);
}

const isDirectRun = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isDirectRun) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
