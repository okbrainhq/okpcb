import { describe, expect, it } from 'vitest';
import {
  candidateCheckRequest,
  planRouteDraftCommit,
  planTraceCommit,
  planViaCommit,
  ROUTE_GRID_UM,
  snapPoint,
  snapToGrid,
  traceFromDraft,
  traceStartAndVertices,
  viaFromDraft,
} from './route-draft';
import type { RouteDraftItem } from './route-draft';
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
    expect(plan.operations).toEqual([{ type: 'add_trace', trace }]);
    expect(plan.candidates).toEqual([trace]);
    expect(plan.candidates[0]).toBe(trace);
    expect(plan.ignoreObjects).toEqual([]);
  });

  it('update_trace ignores the edited object id', () => {
    const plan = planTraceCommit({ trace, editingTraceId: 't1' });
    expect(plan.operations).toEqual([{ type: 'update_trace', trace }]);
    expect(plan.ignoreObjects).toEqual(['t1']);
  });

  it('add_via uses the exact via object', () => {
    const plan = planViaCommit({ via, editingViaId: null });
    expect(plan.operations).toEqual([{ type: 'add_via', via }]);
    expect(plan.candidates).toEqual([via]);
    expect(plan.candidates[0]).toBe(via);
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

describe('planRouteDraftCommit (multi-via route)', () => {
  const items: RouteDraftItem[] = [
    {
      kind: 'trace',
      id: 't1',
      layer: 'F.Cu',
      widthUm: 200,
      start: { x_um: 0, y_um: 0 },
      vertices: [{ x_um: 1000, y_um: 0 }],
    },
    {
      kind: 'via',
      id: 'v1',
      position: { x_um: 1000, y_um: 0 },
      diameterUm: 600,
      drillUm: 300,
    },
    {
      kind: 'trace',
      id: 't2',
      layer: 'B.Cu',
      widthUm: 200,
      start: { x_um: 1000, y_um: 0 },
      vertices: [{ x_um: 1000, y_um: 2000 }],
    },
  ];

  it('maps trace+via+trace to 3 candidates and 3 ops in order, reusing instances', () => {
    const plan = planRouteDraftCommit({ items, netId: 'n1', editingTraceId: null });
    expect(plan.candidates).toHaveLength(3);
    expect(plan.operations).toHaveLength(3);
    expect(plan.ignoreObjects).toEqual([]);

    const [c0, c1, c2] = plan.candidates;
    const [o0, o1, o2] = plan.operations;

    expect(o0).toEqual({ type: 'add_trace', trace: c0 });
    expect(o1).toEqual({ type: 'add_via', via: c1 });
    expect(o2).toEqual({ type: 'add_trace', trace: c2 });

    // Same-instance reuse invariant between candidates and operations.
    if (o0?.type !== 'add_trace') throw new Error('expected add_trace');
    expect(o0.trace).toBe(c0);
    if (o1?.type !== 'add_via') throw new Error('expected add_via');
    expect(o1.via).toBe(c1);
    if (o2?.type !== 'add_trace') throw new Error('expected add_trace');
    expect(o2.trace).toBe(c2);

    // The via sits at the shared endpoint so the two segments connect.
    expect(c1).toMatchObject({
      position: { x_um: 1000, y_um: 0 },
      span: ['F.Cu', 'B.Cu'],
    });
  });

  it('editing the first trace uses update_trace and ignoreObjects=[editingTraceId]', () => {
    const plan = planRouteDraftCommit({ items, netId: 'n1', editingTraceId: 't1' });
    expect(plan.operations[0]).toMatchObject({ type: 'update_trace' });
    expect(plan.operations[1]).toMatchObject({ type: 'add_via' });
    expect(plan.operations[2]).toMatchObject({ type: 'add_trace' });
    expect(plan.ignoreObjects).toEqual(['t1']);
  });

  it('produces byte-identical candidates and committed operations', () => {
    const plan = planRouteDraftCommit({ items, netId: 'n1', editingTraceId: null });
    const prepared = prepareCopperCommit({
      projectId: 'proj_1',
      author: 'human:web:s',
      expectedRevision: 3,
      strictDrc: false,
      plan,
    });

    expect(prepared.checkRequest.candidates).toHaveLength(3);
    expect(prepared.envelope.envelope.operations).toHaveLength(3);

    prepared.envelope.envelope.operations.forEach((op, i) => {
      const candidate = prepared.checkRequest.candidates[i];
      if (!candidate) throw new Error('expected candidate');
      if (op.type === 'add_trace') {
        expect(JSON.stringify(candidate)).toBe(JSON.stringify(op.trace));
      } else if (op.type === 'add_via') {
        expect(JSON.stringify(candidate)).toBe(JSON.stringify(op.via));
      } else {
        throw new Error(`unexpected op type ${op.type}`);
      }
    });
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
