import { http, HttpResponse } from 'msw';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { apiOpsTransport, checkCandidates } from './mutations';
import { addTrace } from '../operations/builders';
import { freezeEnvelope } from '../operations/submit';
import { server } from '../test/server';
import type { TraceObject } from './wire';

afterEach(() => {
  server.resetHandlers();
});

const trace: TraceObject = {
  id: 't1',
  net_id: 'n1',
  layer: 'F.Cu',
  width_um: 200,
  start: { x_um: 0, y_um: 0 },
  path: [{ kind: 'line', to: { x_um: 1000, y_um: 0 } }],
};

const result = {
  project_id: 'proj_1',
  op_id: 'op_abc',
  previous_revision: 3,
  revision: 4,
  persisted: true,
  replayed: false,
  results: [],
  diagnostic_delta: { added: [], removed: [] },
};

describe('apiOpsTransport.commit', () => {
  it('sends exactly one /ops envelope with the frozen bytes and correct ids', async () => {
    const bodies: string[] = [];
    let requestCount = 0;
    server.use(
      http.post('/api/v1/projects/:id/ops', async ({ request, params }) => {
        requestCount += 1;
        bodies.push(await request.text());
        return HttpResponse.json({ ...result, project_id: params.id });
      }),
    );

    const envelope = freezeEnvelope({
      opId: 'op_abc',
      author: 'human:web:s',
      expectedRevision: 3,
      strictDrc: false,
      operations: [addTrace(trace)],
    });

    const res = await apiOpsTransport.commit('proj_1', envelope.envelope, envelope.bodyBytes);
    expect(res.status).toBe(200);
    expect(requestCount).toBe(1);
    expect(bodies[0]).toBe(envelope.bodyBytes);

    const parsed = JSON.parse(bodies[0] as string) as {
      op_id: string;
      author: string;
      expected_revision: number;
      strict_drc: boolean;
      operations: unknown;
    };
    expect(parsed.op_id).toBe('op_abc');
    expect(parsed.author).toBe('human:web:s');
    expect(parsed.expected_revision).toBe(3);
    expect(parsed.strict_drc).toBe(false);
    expect(parsed.operations).toEqual([{ type: 'add_trace', trace }]);
  });

  it('is byte-identical across a retry', async () => {
    const bodies: string[] = [];
    server.use(
      http.post('/api/v1/projects/:id/ops', async ({ request, params }) => {
        bodies.push(await request.text());
        return HttpResponse.json({ ...result, project_id: params.id });
      }),
    );
    const envelope = freezeEnvelope({
      opId: 'op_abc',
      author: 'human:web:s',
      expectedRevision: 3,
      strictDrc: false,
      operations: [addTrace(trace)],
    });
    await apiOpsTransport.commit('proj_1', envelope.envelope, envelope.bodyBytes);
    await apiOpsTransport.commit('proj_1', envelope.envelope, envelope.bodyBytes);
    expect(bodies).toHaveLength(2);
    expect(bodies[0]).toBe(bodies[1]);
  });
});

describe('apiOpsTransport.validate', () => {
  it('hits /ops/validate', async () => {
    const validate = vi.fn(() =>
      HttpResponse.json({ ...result, persisted: false, previous_revision: 3 }),
    );
    server.use(http.post('/api/v1/projects/:id/ops/validate', validate));
    const envelope = freezeEnvelope({
      opId: 'op_abc',
      author: 'human:web:s',
      expectedRevision: 3,
      strictDrc: false,
      operations: [addTrace(trace)],
    });
    const res = await apiOpsTransport.validate('proj_1', envelope.envelope, envelope.bodyBytes);
    expect(res.status).toBe(200);
    expect(res.data?.persisted).toBe(false);
  });
});

describe('checkCandidates', () => {
  it('posts the exact candidate objects to /copper/candidates/check', async () => {
    let sent: unknown;
    server.use(
      http.post('/api/v1/projects/:id/copper/candidates/check', async ({ request }) => {
        sent = await request.json();
        return HttpResponse.json({
          legal: true,
          collisions: [],
          diagnostics: [],
          connectivity_delta: { joined: [], split: [] },
        });
      }),
    );
    const res = await checkCandidates('proj_1', {
      candidates: [trace],
      ignore_objects: [],
      strict_rules: false,
    });
    expect(res.legal).toBe(true);
    expect(sent).toEqual({ candidates: [trace], ignore_objects: [], strict_rules: false });
  });
});
