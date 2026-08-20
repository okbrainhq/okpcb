// Cooperative lease session for long edits (phase8 §9).
//
// A lease is transient, cooperative state — not authorization and not project
// history. It is acquired when a long-edit tool (route/via/region/outline) is
// entered, renewed ahead of the server-reported `expires_at`, and released
// best-effort on tool exit/unload. The exact session author is used in every
// operation envelope while leased, so two browser tabs never share ownership.

import { ApiError, classifyError } from '../api/errors';
import type { ApiProblem } from '../api/errors';
import type { ErrorEnvelope, LeaseState } from '../api/wire';
import { newUuid } from './op-id';

export const SESSION_ID_KEY = 'okpcb.session-id';
export const AUTHOR_PREFIX = 'human:web:';

/**
 * The per-tab session author. Backed by `sessionStorage`, so it is stable
 * across reloads within a tab but distinct across tabs.
 */
export function sessionAuthor(): string {
  let id = sessionStorage.getItem(SESSION_ID_KEY);
  if (!id) {
    id = newUuid();
    sessionStorage.setItem(SESSION_ID_KEY, id);
  }
  return `${AUTHOR_PREFIX}${id}`;
}

/** Lease transport, decoupled from the typed client for test injection. */
export interface LeaseTransport {
  acquire(
    projectId: string,
    author: string,
  ): Promise<{ status: number; data: LeaseState | undefined; error: ErrorEnvelope | undefined }>;
  release(
    projectId: string,
    author: string,
  ): Promise<{ status: number; error: ErrorEnvelope | undefined }>;
}

/**
 * Millisecond delay before the next renewal, given an active lease and the
 * current time. Renews at `renewFraction` of the TTL (default halfway), never
 * after `expires_at`.
 */
export function computeRenewDelayMs(lease: LeaseState, now: number, renewFraction = 0.5): number {
  const expiresAt = lease.expires_at ?? lease.acquired_at;
  const ttl = Math.max(0, expiresAt - lease.acquired_at);
  const lead = ttl * renewFraction;
  return Math.max(0, expiresAt - now - lead);
}

export type LeasePhase = 'idle' | 'acquiring' | 'held' | 'releasing' | 'failed';

export interface LeaseSessionOptions {
  readonly transport: LeaseTransport;
  readonly author: string;
  readonly now?: () => number;
  readonly renewFraction?: number;
  readonly onChange?: (phase: LeasePhase, lease: LeaseState | null) => void;
}

/**
 * A single-project lease session. Owns the renewal timer and exposes
 * acquire/renew/release with explicit phase transitions. `release` is idempotent
 * and always safe to call; unload cleanup relies on server expiry for correctness.
 */
export class LeaseSession {
  private lease: LeaseState | null = null;
  private timer: ReturnType<typeof setTimeout> | null = null;
  private readonly transport: LeaseTransport;
  private readonly author: string;
  private readonly now: () => number;
  private readonly renewFraction: number;
  private readonly onChange: ((phase: LeasePhase, lease: LeaseState | null) => void) | undefined;

  phase: LeasePhase = 'idle';

  constructor(
    private readonly projectId: string,
    options: LeaseSessionOptions,
  ) {
    this.transport = options.transport;
    this.author = options.author;
    this.now = options.now ?? (() => Date.now());
    this.renewFraction = options.renewFraction ?? 0.5;
    this.onChange = options.onChange;
  }

  get current(): LeaseState | null {
    return this.lease;
  }

  private setPhase(phase: LeasePhase): void {
    this.phase = phase;
    this.onChange?.(phase, this.lease);
  }

  private clearTimer(): void {
    if (this.timer !== null) {
      clearTimeout(this.timer);
      this.timer = null;
    }
  }

  /** Acquire (or re-acquire after a gap) the lease and start renewal. */
  async acquire(): Promise<LeaseState> {
    this.clearTimer();
    this.setPhase('acquiring');
    const result = await this.transport.acquire(this.projectId, this.author);
    if (result.status !== 200 || !result.data) {
      this.lease = null;
      this.setPhase('failed');
      throw new ApiError(classifyError(result.status, result.error));
    }
    this.lease = result.data;
    this.setPhase('held');
    this.scheduleRenew();
    return result.data;
  }

  /** Renew the held lease. Returns the refreshed lease state. */
  async renew(): Promise<LeaseState> {
    if (!this.lease) {
      return this.acquire();
    }
    const result = await this.transport.acquire(this.projectId, this.author);
    if (result.status !== 200 || !result.data) {
      this.lease = null;
      this.setPhase('failed');
      throw new ApiError(classifyError(result.status, result.error));
    }
    this.lease = result.data;
    this.scheduleRenew();
    return result.data;
  }

  private scheduleRenew(): void {
    this.clearTimer();
    const lease = this.lease;
    if (!lease) return;
    const delay = computeRenewDelayMs(lease, this.now(), this.renewFraction);
    this.timer = setTimeout(() => {
      void this.renew().catch(() => {
        // A failed renewal already moved the session to `failed`; the draft is
        // preserved by the caller and the commit queue must stay paused.
      });
    }, delay);
  }

  /**
   * Release the lease (best-effort). Always clears the timer and returns the
   * session to idle; a failed DELETE is surfaced as an `ApiProblem` rather than
   * thrown, because correctness rests on server expiry.
   */
  async release(): Promise<ApiProblem | null> {
    this.clearTimer();
    if (!this.lease) {
      return null;
    }
    this.setPhase('releasing');
    const result = await this.transport.release(this.projectId, this.author);
    this.lease = null;
    this.setPhase('idle');
    if (result.status === 204) {
      return null;
    }
    return classifyError(result.status, result.error);
  }

  /** Stop the renewal timer without a network call (unmount/unload). */
  dispose(): void {
    this.clearTimer();
  }
}
