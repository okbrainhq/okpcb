import { describe, expect, it } from 'vitest';
import {
  candidateCheckRequest,
  planTraceCommit,
  planViaCommit,
  ROUTE_GRID_UM,
  snapPoint,
  snapToGrid,
  traceFromDraft,
  traceStartAndVertices,
  viaFromDraft,
} from './route-draft';
import { prepareCopperCommit } from './route-commit';
import type { TraceObject, ViaObject } from '../../api/wire';

describe('grid snapping', () => {
  it('snaps a scalar to the 100 µm grid', () => {
    expect(snapToGrid(0)).toBe(0);
    expect(snapToGrid(147)).toBe(100);
    expect(snapToGrid(150)).toBe(200);
    expect(snapToGrid(-149)).toBe(-100);
    expect(snapToGrid(-151)).toBe(-200);
  });

  it('snaps a point', () => {
    expect(snapPoint({ x: 147, y: 249 })).toEqual({ x_um: 100, y_um: 200 });
  });
});

describe('traceFromDraft', () => {
  it('builds line segments from start through vertices', () => {
    const trace = traceFromDraft({
      id: 't1',
      netId: 'n1',
      layer: 'F.Cu',
      widthUm: 200,
      start: { x_um: 0, y_um: 0 },
      vertices: [
        { x_um: 1000, y_um: 0 },
        { x_um: 1000, y_um: 2000 },
      ],
    });
    expect(trace).toEqual({
      id: 't1',
      net_id: 'n1',
      layer: 'F.Cu',
      width_um: 200,
      start: { x_um: 0, y_um: 0 },
      path: [
        { kind: 'line', to: { x_um: 1000, y_um: 0 } },
        { kind: 'line', to: { x_um: 1000, y_um: 2000 } },
      ],
    });
  });
});

describe('viaFromDraft', () => {
  it('builds a through via', () => {
    const via = viaFromDraft({
      id: 'v1',
      netId: 'n1',
      position: { x_um: 500, y_um: 500 },
      diameterUm: 600,
      drillUm: 300,
    });
    expect(via).toEqual({
      id: 'v1',
      net_id: 'n1',
      position: { x_um: 500, y_um: 500 },
      diameter_um: 600,
      drill_um: 300,
      span: ['F.Cu', 'B.Cu'],
    });
  });
});

describe('commit plans reuse the candidate object unchanged', () => {
  const trace: TraceObject = traceFromDraft({
    id: 't1',
    netId: 'n1',
    layer: 'F.Cu',
    widthUm: 200,
    start: { x_um: 0, y_um: 0 },
    vertices: [{ x_um: 1000, y_um: 0 }],
  });
  const via: ViaObject = viaFromDraft({
    id: 'v1',
    netId: 'n1',
    position: { x_um: 500, y_um: 500 },
    diameterUm: 600,
    drillUm: 300,
  });

  it('add_trace uses the exact trace object', () => {
    const plan = planTraceCommit({ trace, editingTraceId: null });
    expect(plan.operation).toEqual({ type: 'add_trace', trace });
    expect(plan.candidate).toBe(trace);
    expect(plan.ignoreObjects).toEqual([]);
  });

  it('update_trace ignores the edited object id', () => {
    const plan = planTraceCommit({ trace, editingTraceId: 't1' });
    expect(plan.operation).toEqual({ type: 'update_trace', trace });
    expect(plan.ignoreObjects).toEqual(['t1']);
  });

  it('add_via uses the exact via object', () => {
    const plan = planViaCommit({ via, editingViaId: null });
    expect(plan.operation).toEqual({ type: 'add_via', via });
    expect(plan.candidate).toBe(via);
  });

  it('candidateCheckRequest carries exact candidates', () => {
    const req = candidateCheckRequest([trace], ['t1'], false);
    expect(req.candidates[0]).toBe(trace);
    expect(req.ignore_objects).toEqual(['t1']);
    expect(req.strict_rules).toBe(false);
  });
});

describe('prepareCopperCommit (check == commit, byte-level)', () => {
  const trace: TraceObject = traceFromDraft({
    id: 't1',
    netId: 'n1',
    layer: 'F.Cu',
    widthUm: 200,
    start: { x_um: 0, y_um: 0 },
    vertices: [{ x_um: 1000, y_um: 0 }],
  });

  it('reuses the same trace object in the check request and the commit op', () => {
    const plan = planTraceCommit({ trace, editingTraceId: null });
    const prepared = prepareCopperCommit({
      projectId: 'proj_1',
      author: 'human:web:s',
      expectedRevision: 3,
      strictDrc: false,
      plan,
    });

    // The candidate object is the same instance as the committed operation's trace.
    expect(prepared.checkRequest.candidates[0]).toBe(trace);
    const op = prepared.envelope.envelope.operations[0];
    if (!op || op.type !== 'add_trace') throw new Error('expected add_trace');
    expect(op.trace).toBe(trace);

    // Serialized bytes are identical between the candidate and the committed object.
    expect(JSON.stringify(prepared.checkRequest.candidates[0])).toBe(JSON.stringify(op.trace));

    // strict_drc defaults false and expected_revision/op_id are correct.
    expect(prepared.envelope.envelope.strict_drc).toBe(false);
    expect(prepared.envelope.envelope.expected_revision).toBe(3);
    expect(prepared.envelope.envelope.op_id).toMatch(/^op_/);
  });
});

describe('traceStartAndVertices', () => {
  it('decomposes line-only traces and rejects arcs', () => {
    const lineOnly: TraceObject = {
      id: 't1',
      net_id: 'n1',
      layer: 'F.Cu',
      width_um: 200,
      start: { x_um: 0, y_um: 0 },
      path: [{ kind: 'line', to: { x_um: 1000, y_um: 0 } }],
    };
    expect(traceStartAndVertices(lineOnly)).toEqual({
      start: { x_um: 0, y_um: 0 },
      vertices: [{ x_um: 1000, y_um: 0 }],
    });

    const withArc: TraceObject = {
      ...lineOnly,
      path: [
        {
          kind: 'arc',
          to: { x_um: 1000, y_um: 0 },
          center: { x_um: 500, y_um: 0 },
          direction: 'cw',
        },
      ],
    };
    expect(traceStartAndVertices(withArc)).toBeNull();
  });
});

describe('ROUTE_GRID_UM', () => {
  it('is 100 µm', () => {
    expect(ROUTE_GRID_UM).toBe(100);
  });
});
