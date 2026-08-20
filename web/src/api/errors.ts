// Typed error classification for the frozen v1 `ErrorEnvelope`. Only generated
// envelopes are normalized into a UI `ApiProblem`; the original envelope is
// retained for support details.

import type { components } from './generated/v1';
import type { ErrorEnvelope } from './wire';

export type ApiProblemKind =
  | 'not_found'
  | 'revision_conflict'
  | 'op_id_conflict'
  | 'lease_conflict'
  | 'schema_invalid'
  | 'semantic_invalid'
  | 'unknown';

export interface ApiProblem {
  readonly kind: ApiProblemKind;
  readonly status: number;
  readonly code: string;
  readonly message: string;
  readonly path: string | null;
  readonly currentRevision: number | null;
  readonly diagnostics: components['schemas']['Diagnostic'][];
  readonly envelope: ErrorEnvelope | null;
}

export class ApiError extends Error {
  readonly problem: ApiProblem;

  constructor(problem: ApiProblem) {
    super(problem.message);
    this.name = 'ApiError';
    this.problem = problem;
  }
}

/**
 * Normalize an HTTP status + optional generated `ErrorEnvelope` into a UI
 * problem. The mapping follows the frozen codes emitted by the kernel:
 *   - 404 NOT_FOUND
 *   - 409 REVISION_CONFLICT | OP_ID_CONFLICT | LEASE_CONFLICT
 *   - 422 SCHEMA_INVALID | SEMANTIC_INVALID
 */
export function classifyError(status: number, envelope: ErrorEnvelope | undefined): ApiProblem {
  const code = envelope?.error.code ?? 'UNKNOWN';
  const message = envelope?.error.message ?? `HTTP ${status}`;

  let kind: ApiProblemKind = 'unknown';
  if (status === 404) {
    kind = 'not_found';
  } else if (status === 409) {
    if (code === 'REVISION_CONFLICT') kind = 'revision_conflict';
    else if (code === 'OP_ID_CONFLICT') kind = 'op_id_conflict';
    else if (code === 'LEASE_CONFLICT') kind = 'lease_conflict';
  } else if (status === 422) {
    if (code === 'SCHEMA_INVALID') kind = 'schema_invalid';
    else if (code === 'SEMANTIC_INVALID') kind = 'semantic_invalid';
  }

  return {
    kind,
    status,
    code,
    message,
    path: envelope?.error.path ?? null,
    currentRevision: envelope?.error.current_revision ?? null,
    diagnostics: envelope?.error.diagnostics ?? [],
    envelope: envelope ?? null,
  };
}

/** True when the problem is a revision conflict that carries a current revision. */
export function isRevisionConflict(problem: ApiProblem): problem is ApiProblem & {
  readonly kind: 'revision_conflict';
  readonly currentRevision: number;
} {
  return problem.kind === 'revision_conflict' && problem.currentRevision !== null;
}
