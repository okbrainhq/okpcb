import { describe, expect, it, vi } from 'vitest';
import { setProjectName } from './builders';
import {
  classifySubmitResult,
  commitEnvelope,
  freezeEnvelope,
  reapplyEnvelope,
  submit,
} from './submit';
import type { OpsTransport } from './submit';
import type { ErrorEnvelope, OperationResult } from '../api/wire';

function envelopeError(
  code: string,
  currentRevision: number | null = null,
  path: string | null = null,
): ErrorEnvelope {
  return {
    error: {
      code,
      message: `${code} happened`,
      path,
      current_revision: currentRevision,
      diagnostics: [],
    },
  };
}

function committedResult(previousRevision: number, revision: number): OperationResult {
  return {
    project_id: 'proj_1',
    op_id: 'op_x',
    previous_revision: previousRevision,
    revision,
    persisted: true,
    replayed: false,
    results: [],
    diagnostic_delta: { added: [], removed: [] },
  };
}

function makeTransport(overrides: Partial<OpsTransport> = {}) {
  const validate = vi.fn<OpsTransport['validate']>(() =>
    Promise.resolve({ status: 200, data: committedResult(1, 2), error: undefined }),
  );
  const commit = vi.fn<OpsTransport['commit']>(() =>
    Promise.resolve({ status: 200, data: committedResult(1, 2), error: undefined }),
  );
  if (overrides.validate) validate.mockImplementation(overrides.validate);
  if (overrides.commit) commit.mockImplementation(overrides.commit);
  return { validate, commit };
}

describe('freezeEnvelope', () => {
  it('serializes exactly once with deterministic field order and freezes the envelope', () => {
    const frozen = freezeEnvelope({
      opId: 'op_abc',
      author: 'human:web:s',
      expectedRevision: 3,
      strictDrc: false,
      operations: [setProjectName('Demo')],
    });
    expect(frozen.bodyBytes).toBe(JSON.stringify(frozen.envelope));
    expect(Object.isFrozen(frozen.envelope)).toBe(true);
    expect(frozen.envelope).toEqual({
      op_id: 'op_abc',
      author: 'human:web:s',
      expected_revision: 3,
      strict_drc: false,
      operations: [{ type: 'set_project_name', name: 'Demo' }],
    });
  });
});

describe('classifySubmitResult', () => {
  it('maps success to committed', () => {
    expect(classifySubmitResult(200, undefined, committedResult(1, 2))).toEqual({
      status: 'committed',
      result: committedResult(1, 2),
    });
  });

  it('maps the three 409 codes distinctly', () => {
    expect(
      classifySubmitResult(409, envelopeError('REVISION_CONFLICT', 5, '/expected_revision')),
    ).toMatchObject({
      status: 'revision_conflict',
      problem: { kind: 'revision_conflict', currentRevision: 5 },
    });
    expect(
      classifySubmitResult(409, envelopeError('OP_ID_CONFLICT', null, '/op_id')),
    ).toMatchObject({
      status: 'op_id_conflict',
      problem: { kind: 'op_id_conflict' },
    });
    expect(
      classifySubmitResult(409, envelopeError('LEASE_CONFLICT', null, '/author')),
    ).toMatchObject({
      status: 'lease_conflict',
      problem: { kind: 'lease_conflict' },
    });
  });

  it('maps 422 schema/semantic to rejected and 404 to not_found', () => {
    expect(classifySubmitResult(422, envelopeError('SCHEMA_INVALID'))).toMatchObject({
      status: 'rejected',
      problem: { kind: 'schema_invalid' },
    });
    expect(classifySubmitResult(422, envelopeError('SEMANTIC_INVALID'))).toMatchObject({
      status: 'rejected',
      problem: { kind: 'semantic_invalid' },
    });
    expect(classifySubmitResult(404, envelopeError('NOT_FOUND'))).toMatchObject({
      status: 'not_found',
      problem: { kind: 'not_found' },
    });
  });
});

describe('submit state machine', () => {
  const frozen = freezeEnvelope({
    opId: 'op_abc',
    author: 'human:web:s',
    expectedRevision: 3,
    strictDrc: false,
    operations: [setProjectName('Demo')],
  });

  it('commits directly without validateFirst', async () => {
    const { validate, commit } = makeTransport();
    const outcome = await submit({ projectId: 'proj_1', transport: { validate, commit } }, frozen);
    expect(outcome.status).toBe('committed');
    expect(validate).not.toHaveBeenCalled();
    expect(commit).toHaveBeenCalledTimes(1);
    expect(commit).toHaveBeenCalledWith('proj_1', frozen.envelope, frozen.bodyBytes);
  });

  it('validates then commits when validateFirst is set', async () => {
    const { validate, commit } = makeTransport();
    const outcome = await submit({ projectId: 'proj_1', transport: { validate, commit } }, frozen, {
      validateFirst: true,
    });
    expect(outcome.status).toBe('committed');
    expect(validate).toHaveBeenCalledTimes(1);
    expect(commit).toHaveBeenCalledTimes(1);
  });

  it('surfaces a validate rejection without committing', async () => {
    const validate = vi.fn<OpsTransport['validate']>(() =>
      Promise.resolve({ status: 422, data: undefined, error: envelopeError('SEMANTIC_INVALID') }),
    );
    const commit = vi.fn<OpsTransport['commit']>();
    const outcome = await submit({ projectId: 'proj_1', transport: { validate, commit } }, frozen, {
      validateFirst: true,
    });
    expect(outcome.status).toBe('rejected');
    expect(commit).not.toHaveBeenCalled();
  });

  it('reuses the exact bytes and op_id across retries', async () => {
    const bodies: string[] = [];
    const commit = vi.fn<OpsTransport['commit']>((_p: string, _e: unknown, bodyBytes: string) => {
      bodies.push(bodyBytes);
      return Promise.resolve({ status: 200, data: committedResult(1, 2), error: undefined });
    });
    const validate = vi.fn<OpsTransport['validate']>();
    await commitEnvelope({ projectId: 'proj_1', transport: { validate, commit } }, frozen);
    await commitEnvelope({ projectId: 'proj_1', transport: { validate, commit } }, frozen);
    expect(bodies).toHaveLength(2);
    expect(bodies[0]).toBe(frozen.bodyBytes);
    expect(bodies[1]).toBe(frozen.bodyBytes);
    const parsed = JSON.parse(bodies[0] as string) as { op_id: string };
    expect(parsed.op_id).toBe('op_abc');
  });
});

describe('reapplyEnvelope', () => {
  it('builds a fresh envelope with a new op_id and expected_revision', () => {
    const previous = freezeEnvelope({
      opId: 'op_old',
      author: 'human:web:s',
      expectedRevision: 3,
      strictDrc: false,
      operations: [setProjectName('Demo')],
    });
    const reapplied = reapplyEnvelope(previous, {
      expectedRevision: 5,
      operations: [setProjectName('Demo')],
    });
    expect(reapplied.envelope.op_id).not.toBe('op_old');
    expect(reapplied.envelope.expected_revision).toBe(5);
    expect(reapplied.envelope.author).toBe('human:web:s');
    expect(reapplied.envelope.operations).toEqual([{ type: 'set_project_name', name: 'Demo' }]);
  });
});
