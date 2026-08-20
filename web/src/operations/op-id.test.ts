import { describe, expect, it } from 'vitest';
import { isOpId, newOpId, newUuid, OP_ID_PREFIX } from './op-id';

describe('newOpId', () => {
  it('produces an op_-prefixed uuid', () => {
    const id = newOpId();
    expect(id.startsWith(OP_ID_PREFIX)).toBe(true);
    expect(isOpId(id)).toBe(true);
  });

  it('produces distinct ids', () => {
    const a = newOpId();
    const b = newOpId();
    expect(a).not.toBe(b);
  });
});

describe('newUuid', () => {
  it('returns a 36-character uuid', () => {
    expect(newUuid()).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/);
  });
});

describe('isOpId', () => {
  it('rejects non-op ids and malformed lengths', () => {
    expect(isOpId('trace_1234')).toBe(false);
    expect(isOpId('op_short')).toBe(false);
  });
});
