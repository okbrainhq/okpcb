// Stable, project-scoped operation identifiers (phase8 §8.2).
//
// `op_id` is generated once per *intended* commit and stays fixed across
// validation, commit, and byte-identical retry. The server scopes the id to the
// project and uses it as an idempotency key; a fixed reuse on retry is what
// makes an uncertain-outcome resend safe. Rebuilding the envelope, changing
// `expected_revision`, reordering operations, or generating a new id before the
// outcome is known is forbidden.

export const OP_ID_PREFIX = 'op_';

/** Random UUID v4 from `crypto.getRandomValues`, for environments without `randomUUID`. */
function uuidV4(): string {
  const bytes = new Uint8Array(16);
  const cryptoObject = globalThis.crypto;
  cryptoObject.getRandomValues(bytes);
  bytes[6] = (bytes[6]! & 0x0f) | 0x40; // version 4
  bytes[8] = (bytes[8]! & 0x3f) | 0x80; // variant 10
  const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

/**
 * Generate a random UUID v4 string. Prefers `crypto.randomUUID` (browser +
 * Node webcrypto) and falls back to a `getRandomValues`-backed v4 so the code
 * path is deterministic in test environments that lack `randomUUID`. The method
 * is always invoked on the `Crypto` instance so it keeps its `this` binding
 * (jsdom's `randomUUID` rejects a detached call).
 */
export function newUuid(): string {
  const cryptoObject = globalThis.crypto;
  if (cryptoObject && typeof cryptoObject.randomUUID === 'function') {
    return cryptoObject.randomUUID();
  }
  return uuidV4();
}

/**
 * Generate a new `op_id` (`op_<uuid>`).
 */
export function newOpId(): string {
  return `${OP_ID_PREFIX}${newUuid()}`;
}

/** True when `value` looks like a well-formed `op_<uuid>` id. */
export function isOpId(value: string): boolean {
  return value.startsWith(OP_ID_PREFIX) && value.length === OP_ID_PREFIX.length + 36;
}
