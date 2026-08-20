#!/usr/bin/env node
// Drift gate: regenerate the client and byte-compare it with the committed
// `src/api/generated/v1.ts`. Fails on spec drift, tool drift, formatting drift,
// unresolved references, or any network use.
//
//   pnpm api:check

import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { generate } from './generate-api.mjs';

const COMMITTED = fileURLToPath(new URL('../src/api/generated/v1.ts', import.meta.url));

const { contents, sourceDigest } = await generate();

const committed = readFileSync(COMMITTED, 'utf8');
if (contents === committed) {
  console.log(`check-generated-api: OK (byte-identical, sha256 ${sourceDigest})`);
  process.exit(0);
}

// Report a diff without patching the committed file.
const tmp = mkdtempSync(join(tmpdir(), 'okpcb-api-check-'));
const regenPath = join(tmp, 'v1.regen.ts');
writeFileSync(regenPath, contents);

let firstDiff = -1;
const max = Math.max(committed.length, contents.length);
for (let i = 0; i < max; i += 1) {
  if (committed[i] !== contents[i]) {
    firstDiff = i;
    break;
  }
}
const lineOf = (text, index) => {
  let line = 1;
  for (let i = 0; i < index && i < text.length; i += 1) {
    if (text[i] === '\n') line += 1;
  }
  return line;
};

console.error('check-generated-api: DRIFT DETECTED');
if (firstDiff >= 0) {
  console.error(
    `  first byte difference at offset ${firstDiff} (committed line ${lineOf(committed, firstDiff)})`,
  );
}
console.error(`  regenerated output written to: ${regenPath}`);
console.error('  Run `pnpm api:generate` and commit the result.');
rmSync(tmp, { recursive: true, force: true });
process.exit(1);
