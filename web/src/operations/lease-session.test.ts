import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiError } from '../api/errors';
import { computeRenewDelayMs, LeaseSession, sessionAuthor } from './lease-session';
import type { LeaseTransport } from './lease-session';
import type { ErrorEnvelope, LeaseState } from '../api/wire';

afterEach(() => {
  vi.useRealTimers();
});

const lease: LeaseState = { author: 'human:web:s', acquired_at: 1000, expires_at: 61000 };

function makeLeaseTransport() {
  const acquire = vi.fn<LeaseTransport['acquire']>(() =>
    Promise.resolve({ status: 200, data: lease, error: undefined }),
  );
  const release = vi.fn<LeaseTransport['release']>(() =>
    Promise.resolve({ status: 204, error: undefined }),
  );
  return { acquire, release };
}

describe('sessionAuthor', () => {
  it('is human:web:<uuid> and stable across calls', () => {
    const a = sessionAuthor();
    const b = sessionAuthor();
    expect(a).toBe(b);
    expect(a).toMatch(/^human:web:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/);
  });
});

describe('computeRenewDelayMs', () => {
  it('renews halfway through the TTL', () => {
    expect(computeRenewDelayMs(lease, 1000)).toBe(30000);
  });

  it('never schedules past expiry', () => {
    expect(computeRenewDelayMs(lease, 31000)).toBe(0);
  });
});

describe('LeaseSession', () => {
  it('acquires, renews, and releases with phase transitions', async () => {
    vi.useFakeTimers();
    const { acquire, release } = makeLeaseTransport();
    const onChange = vi.fn();
    const session = new LeaseSession('proj_1', {
      transport: { acquire, release },
      author: 'human:web:s',
      now: () => 1000,
      onChange,
    });

    await session.acquire();
    expect(session.phase).toBe('held');
    expect(session.current).toEqual(lease);
    expect(acquire).toHaveBeenCalledTimes(1);

    // Advance past the renewal point (half TTL): renewal re-acquires.
    await vi.advanceTimersByTimeAsync(30000);
    expect(acquire).toHaveBeenCalledTimes(2);
    expect(session.phase).toBe('held');

    await session.release();
    expect(release).toHaveBeenCalledWith('proj_1', 'human:web:s');
    expect(session.phase).toBe('idle');
    expect(session.current).toBeNull();
    expect(onChange).toHaveBeenCalledWith('held', lease);
    expect(onChange).toHaveBeenCalledWith('idle', null);
  });

  it('stops the timer on dispose', async () => {
    vi.useFakeTimers();
    const { acquire, release } = makeLeaseTransport();
    const session = new LeaseSession('proj_1', {
      transport: { acquire, release },
      author: 'human:web:s',
      now: () => 1000,
    });
    await session.acquire();
    session.dispose();
    await vi.advanceTimersByTimeAsync(60000);
    expect(acquire).toHaveBeenCalledTimes(1);
  });

  it('moves to failed and throws on a 409 acquire', async () => {
    const error: ErrorEnvelope = {
      error: {
        code: 'LEASE_CONFLICT',
        message: 'held elsewhere',
        path: '/author',
        current_revision: null,
        diagnostics: [],
      },
    };
    const { acquire, release } = makeLeaseTransport();
    acquire.mockResolvedValueOnce({ status: 409, data: undefined, error });
    const session = new LeaseSession('proj_1', {
      transport: { acquire, release },
      author: 'human:web:s',
    });

    await expect(session.acquire()).rejects.toBeInstanceOf(ApiError);
    expect(session.phase).toBe('failed');
    expect(session.current).toBeNull();
  });
});
