import { beforeEach, describe, expect, it } from 'vitest';
import { useRouteStore } from './route-store';

describe('route store multi-via draft', () => {
  beforeEach(() => {
    useRouteStore.getState().reset();
  });

  it('placeVia completes the current trace, adds a via at the endpoint, and flips layer', () => {
    const store = useRouteStore.getState();
    store.beginRoute({ x_um: 0, y_um: 0 });
    store.addVertex({ x_um: 1000, y_um: 0 });
    store.placeVia();

    const s = useRouteStore.getState();
    expect(s.routeItems).toHaveLength(2);
    expect(s.routeItems[0]).toMatchObject({
      kind: 'trace',
      layer: 'F.Cu',
      start: { x_um: 0, y_um: 0 },
      vertices: [{ x_um: 1000, y_um: 0 }],
    });
    expect(s.routeItems[1]).toMatchObject({
      kind: 'via',
      position: { x_um: 1000, y_um: 0 },
    });
    expect(s.routeLayer).toBe('B.Cu');
    expect(s.routeStart).toEqual({ x_um: 1000, y_um: 0 });
    expect(s.routeVertices).toEqual([]);
  });

  it('placeVia with a bare start places only a via at that start point', () => {
    useRouteStore.getState().beginRoute({ x_um: 500, y_um: 500 });
    useRouteStore.getState().placeVia();

    const s = useRouteStore.getState();
    expect(s.routeItems).toHaveLength(1);
    expect(s.routeItems[0]).toMatchObject({
      kind: 'via',
      position: { x_um: 500, y_um: 500 },
    });
    expect(s.routeLayer).toBe('B.Cu');
  });

  it('addVertex after a via resumes the trace from the via position on the flipped layer', () => {
    const store = useRouteStore.getState();
    store.beginRoute({ x_um: 0, y_um: 0 });
    store.addVertex({ x_um: 1000, y_um: 0 });
    store.placeVia();
    store.addVertex({ x_um: 1000, y_um: 2000 });

    const s = useRouteStore.getState();
    expect(s.routeStart).toEqual({ x_um: 1000, y_um: 0 });
    expect(s.routeVertices).toEqual([{ x_um: 1000, y_um: 2000 }]);
    expect(s.routeLayer).toBe('B.Cu');
  });

  it('addVertex starts a fresh trace when nothing is in progress', () => {
    useRouteStore.getState().addVertex({ x_um: 100, y_um: 200 });

    const s = useRouteStore.getState();
    expect(s.routeStart).toEqual({ x_um: 100, y_um: 200 });
    expect(s.routeVertices).toEqual([]);
  });

  it('finishRoute completes the current trace into items and clears the current trace', () => {
    const store = useRouteStore.getState();
    store.beginRoute({ x_um: 0, y_um: 0 });
    store.addVertex({ x_um: 1000, y_um: 0 });
    store.finishRoute();

    const s = useRouteStore.getState();
    expect(s.routeItems).toHaveLength(1);
    expect(s.routeItems[0]).toMatchObject({ kind: 'trace' });
    expect(s.routeStart).toBeNull();
    expect(s.routeVertices).toEqual([]);
  });

  it('finishRoute with a bare start adds nothing', () => {
    useRouteStore.getState().beginRoute({ x_um: 0, y_um: 0 });
    useRouteStore.getState().finishRoute();

    const s = useRouteStore.getState();
    expect(s.routeItems).toEqual([]);
    expect(s.routeStart).toBeNull();
  });

  it('undo pops the last vertex of the current trace', () => {
    const store = useRouteStore.getState();
    store.beginRoute({ x_um: 0, y_um: 0 });
    store.addVertex({ x_um: 1000, y_um: 0 });
    store.addVertex({ x_um: 1000, y_um: 2000 });
    store.undo();

    const s = useRouteStore.getState();
    expect(s.routeVertices).toEqual([{ x_um: 1000, y_um: 0 }]);
  });

  it('undo removes a bare current trace', () => {
    useRouteStore.getState().beginRoute({ x_um: 0, y_um: 0 });
    useRouteStore.getState().undo();

    const s = useRouteStore.getState();
    expect(s.routeStart).toBeNull();
    expect(s.routeItems).toEqual([]);
  });

  it('undo at a via junction pops the via and restores the previous trace and layer', () => {
    const store = useRouteStore.getState();
    store.beginRoute({ x_um: 0, y_um: 0 });
    store.addVertex({ x_um: 1000, y_um: 0 });
    store.placeVia();
    store.addVertex({ x_um: 1000, y_um: 2000 });
    store.undo(); // pop the vertex
    store.undo(); // empty trace at the via → pop via, restore previous trace

    const s = useRouteStore.getState();
    expect(s.routeItems).toEqual([]);
    expect(s.routeStart).toEqual({ x_um: 0, y_um: 0 });
    expect(s.routeVertices).toEqual([{ x_um: 1000, y_um: 0 }]);
    expect(s.routeLayer).toBe('F.Cu');
  });

  it('placeVia is a no-op when the current trace is a bare start already on a via', () => {
    const store = useRouteStore.getState();
    store.beginRoute({ x_um: 0, y_um: 0 });
    store.addVertex({ x_um: 1000, y_um: 0 });
    store.placeVia(); // trace(0,0→1000,0) + via at (1000,0); routeStart=(1000,0), layer B.Cu
    store.placeVia(); // duplicate via at the same point → no-op

    const s = useRouteStore.getState();
    expect(s.routeItems).toHaveLength(2); // still just trace + via, no second via
    expect(s.routeLayer).toBe('B.Cu'); // not flipped back to F.Cu
    expect(s.routeStart).toEqual({ x_um: 1000, y_um: 0 });
  });

  it('draft-changing setters clear a previous check result', () => {
    const result = {
      legal: true,
      collisions: [],
      diagnostics: [],
      connectivity_delta: { joined: [], split: [] },
    };

    const store = useRouteStore.getState();
    store.setCheckResult(result);
    store.setRouteNet('net_1');
    expect(useRouteStore.getState().checkResult).toBeNull();

    store.setCheckResult(result);
    store.setRouteLayer('B.Cu');
    expect(useRouteStore.getState().checkResult).toBeNull();

    store.setCheckResult(result);
    store.setRouteWidth(400);
    expect(useRouteStore.getState().checkResult).toBeNull();

    store.setCheckResult(result);
    store.setViaSizes(700, 350);
    expect(useRouteStore.getState().checkResult).toBeNull();
  });

  it('clearRoute resets routeItems and the current trace', () => {
    const store = useRouteStore.getState();
    store.beginRoute({ x_um: 0, y_um: 0 });
    store.addVertex({ x_um: 1000, y_um: 0 });
    store.placeVia();
    store.clearRoute();

    const s = useRouteStore.getState();
    expect(s.routeItems).toEqual([]);
    expect(s.routeStart).toBeNull();
    expect(s.routeVertices).toEqual([]);
    expect(s.editingTraceId).toBeNull();
  });
});
