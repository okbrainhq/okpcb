import { describe, expect, it } from 'vitest';
import { classifyError, isRevisionConflict } from './errors';
import type { ErrorEnvelope } from './wire';

function env(code: string, message: string, currentRevision: number | null = null): ErrorEnvelope {
  return {
    error: {
      code,
      message,
      path: null,
      current_revision: currentRevision,
      diagnostics: [],
    },
  };
}

describe('classifyError', () => {
  it('classifies 404 as not_found', () => {
    expect(classifyError(404, env('NOT_FOUND', 'project missing')).kind).toBe('not_found');
  });

  it('classifies 409 REVISION_CONFLICT and carries the current revision', () => {
    const problem = classifyError(409, env('REVISION_CONFLICT', 'stale', 7));
    expect(problem.kind).toBe('revision_conflict');
    expect(isRevisionConflict(problem)).toBe(true);
    if (isRevisionConflict(problem)) expect(problem.currentRevision).toBe(7);
  });

  it('classifies 409 OP_ID_CONFLICT', () => {
    expect(classifyError(409, env('OP_ID_CONFLICT', 'id reuse')).kind).toBe('op_id_conflict');
  });

  it('classifies 409 LEASE_CONFLICT', () => {
    expect(classifyError(409, env('LEASE_CONFLICT', 'held elsewhere')).kind).toBe('lease_conflict');
  });

  it('classifies 422 SCHEMA_INVALID', () => {
    expect(classifyError(422, env('SCHEMA_INVALID', 'bad schema')).kind).toBe('schema_invalid');
  });

  it('classifies 422 SEMANTIC_INVALID', () => {
    expect(classifyError(422, env('SEMANTIC_INVALID', 'bad semantic')).kind).toBe(
      'semantic_invalid',
    );
  });

  it('classifies unexpected statuses as unknown', () => {
    expect(classifyError(500, undefined).kind).toBe('unknown');
    expect(classifyError(418, env('TEAPOT', '')).kind).toBe('unknown');
  });
});
