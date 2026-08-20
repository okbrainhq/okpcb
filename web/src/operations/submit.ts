// Frozen-envelope validate→commit state machine (phase8 §8).
//
// Every persistent change is one public operation envelope POSTed to /ops. The
// envelope is built once, deep-frozen, and serialized exactly once; the exact
// bytes are reused for validation, commit, and any uncertain-outcome retry so
// the server's `op_id` idempotency key sees byte-identical bodies. This module
// performs no geometry, legality, or revision arithmetic itself — it only
// freezes the caller's operation items and interprets the server's response.

import { classifyError } from '../api/errors';
import type { ApiProblem } from '../api/errors';
import type { ErrorEnvelope, Operation, OperationEnvelope, OperationResult } from '../api/wire';
import { newOpId } from './op-id';

/** A transport call result, decoupled from DOM `Response` so tests can mock it. */
export interface OpsCallResult<T> {
  readonly status: number;
  readonly data: T | undefined;
  readonly error: ErrorEnvelope | undefined;
}

/**
 * The mutation transport. The real implementation (src/api/mutations.ts) drives
 * the typed `apiClient` and reuses `bodyBytes` verbatim via a body serializer.
 */
export interface OpsTransport {
  validate(
    projectId: string,
    envelope: OperationEnvelope,
    bodyBytes: string,
  ): Promise<OpsCallResult<OperationResult>>;
  commit(
    projectId: string,
    envelope: OperationEnvelope,
    bodyBytes: string,
  ): Promise<OpsCallResult<OperationResult>>;
}

/** A frozen envelope plus its exact serialized bytes. */
export interface FrozenEnvelope {
  readonly envelope: OperationEnvelope;
  readonly bodyBytes: string;
}

export interface EnvelopeInput {
  readonly opId: string;
  readonly author: string;
  readonly expectedRevision: number;
  readonly strictDrc: boolean;
  readonly operations: readonly Operation[];
}

/**
 * Build a frozen envelope with deterministic field order and serialize it
 * exactly once. The returned `bodyBytes` must be the only serialization ever
 * sent for this `opId`; retry reuses the same `FrozenEnvelope` instance.
 */
export function freezeEnvelope(input: EnvelopeInput): FrozenEnvelope {
  const operations: Operation[] = input.operations.map((op) => ({ ...op }));
  const envelope: OperationEnvelope = {
    op_id: input.opId,
    author: input.author,
    expected_revision: input.expectedRevision,
    strict_drc: input.strictDrc,
    operations,
  };
  // Freeze for accidental-mutation safety; the stored type stays the contract type.
  Object.freeze(operations);
  Object.freeze(envelope);
  return { envelope, bodyBytes: JSON.stringify(envelope) };
}

/** The resolved outcome of a submit/commit attempt. */
export type SubmitOutcome =
  | { status: 'committed'; result: OperationResult }
  | { status: 'revision_conflict'; problem: ApiProblem }
  | { status: 'op_id_conflict'; problem: ApiProblem }
  | { status: 'lease_conflict'; problem: ApiProblem }
  | { status: 'rejected'; problem: ApiProblem }
  | { status: 'not_found'; problem: ApiProblem }
  | { status: 'failed'; problem: ApiProblem };

/**
 * Map an HTTP status + optional error envelope (+ success payload) to the
 * discriminated submit outcome. `422 SCHEMA_INVALID`/`SEMANTIC_INVALID` are
 * both `rejected`; the three `409` codes are kept distinct so the UI can pick
 * the right recovery flow.
 */
export function classifySubmitResult(
  status: number,
  error: ErrorEnvelope | undefined,
  data?: OperationResult,
): SubmitOutcome {
  if (status === 200 && data) {
    return { status: 'committed', result: data };
  }
  const problem = classifyError(status, error);
  switch (problem.kind) {
    case 'revision_conflict':
      return { status: 'revision_conflict', problem };
    case 'op_id_conflict':
      return { status: 'op_id_conflict', problem };
    case 'lease_conflict':
      return { status: 'lease_conflict', problem };
    case 'schema_invalid':
    case 'semantic_invalid':
      return { status: 'rejected', problem };
    case 'not_found':
      return { status: 'not_found', problem };
    default:
      return { status: 'failed', problem };
  }
}

export interface SubmitContext {
  readonly projectId: string;
  readonly transport: OpsTransport;
}

export interface SubmitOptions {
  /** POST the exact frozen envelope to /ops/validate before committing. */
  readonly validateFirst?: boolean;
}

/**
 * Validate (optionally) then commit the exact frozen envelope. Validation is
 * advisory: a successful dry-run proceeds to the authoritative commit, and a
 * rejected/conflicted validate surfaces immediately without committing.
 */
export async function submit(
  context: SubmitContext,
  frozen: FrozenEnvelope,
  options?: SubmitOptions,
): Promise<SubmitOutcome> {
  if (options?.validateFirst) {
    const validation = await context.transport.validate(
      context.projectId,
      frozen.envelope,
      frozen.bodyBytes,
    );
    if (validation.status !== 200 || !validation.data) {
      return classifySubmitResult(validation.status, validation.error);
    }
  }
  const result = await context.transport.commit(
    context.projectId,
    frozen.envelope,
    frozen.bodyBytes,
  );
  return classifySubmitResult(result.status, result.error, result.data);
}

/** Commit only (used when legality is established by a candidate check instead of /ops/validate). */
export function commitEnvelope(
  context: SubmitContext,
  frozen: FrozenEnvelope,
): Promise<SubmitOutcome> {
  return submit(context, frozen);
}

/**
 * Build a fresh envelope for an explicit "reapply to current revision" action
 * after a `409 REVISION_CONFLICT`. This always uses a new `op_id` and the new
 * `expected_revision`; it never mutates or re-sends the rejected envelope. The
 * caller supplies operation items rebuilt from current projections + the user's
 * original intent.
 */
export function reapplyEnvelope(
  previous: FrozenEnvelope,
  next: { expectedRevision: number; operations: readonly Operation[] },
): FrozenEnvelope {
  return freezeEnvelope({
    opId: newOpId(),
    author: previous.envelope.author,
    expectedRevision: next.expectedRevision,
    strictDrc: previous.envelope.strict_drc,
    operations: next.operations,
  });
}
