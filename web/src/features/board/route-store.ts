// Ephemeral route/via draft state (phase8 §5). Nothing here persists to the
// API or enters project history: it is the in-progress tool choice, net/layer/
// width selection, snapped vertices, via placement, and the last candidate-check
// result. Committed copper lives only in the server projections.

import { create } from 'zustand';
import type { CandidateCheckResponse, PointUm } from '../../api/wire';
import { newUuid } from '../../operations/op-id';
import { DEFAULT_VIA_DIAMETER_UM, DEFAULT_VIA_DRILL_UM } from './route-draft';
import type { CopperLayer, RouteDraftItem } from './route-draft';

export type BoardTool = 'select' | 'route' | 'via';

export type RouteStatus = 'idle' | 'checking' | 'committing' | 'committed' | 'error';

export interface SelectedCopper {
  readonly kind: 'trace' | 'via';
  readonly id: string;
}

export interface RouteState {
  tool: BoardTool;

  routeNetId: string | null;
  routeLayer: CopperLayer;
  routeWidthUm: number;
  routeStart: PointUm | null;
  routeVertices: PointUm[];
  /** Completed trace segments and vias placed so far in this multi-via draft. */
  routeItems: RouteDraftItem[];
  editingTraceId: string | null;

  viaPosition: PointUm | null;
  viaDiameterUm: number;
  viaDrillUm: number;
  editingViaId: string | null;

  selectedCopper: SelectedCopper | null;

  checkResult: CandidateCheckResponse | null;
  status: RouteStatus;
  errorMessage: string | null;

  setTool(this: void, tool: BoardTool): void;
  setRouteNet(this: void, netId: string | null): void;
  setRouteLayer(this: void, layer: CopperLayer): void;
  setRouteWidth(this: void, widthUm: number): void;
  beginRoute(this: void, start: PointUm): void;
  addVertex(this: void, point: PointUm): void;
  placeVia(this: void): void;
  finishRoute(this: void): void;
  undo(this: void): void;
  clearRoute(this: void): void;
  beginEditTrace(this: void, traceId: string, start: PointUm, vertices: PointUm[]): void;
  setViaPosition(this: void, position: PointUm | null): void;
  setViaSizes(this: void, diameterUm: number, drillUm: number): void;
  beginEditVia(this: void, viaId: string, position: PointUm): void;
  clearVia(this: void): void;
  setSelectedCopper(this: void, selection: SelectedCopper | null): void;
  setCheckResult(this: void, result: CandidateCheckResponse | null): void;
  setStatus(this: void, status: RouteStatus): void;
  setError(this: void, message: string | null): void;
  reset(this: void): void;
}

const initialState = {
  tool: 'select' as BoardTool,
  routeNetId: null,
  routeLayer: 'F.Cu' as CopperLayer,
  routeWidthUm: 200,
  routeStart: null,
  routeVertices: [] as PointUm[],
  routeItems: [] as RouteDraftItem[],
  editingTraceId: null,
  viaPosition: null,
  viaDiameterUm: DEFAULT_VIA_DIAMETER_UM,
  viaDrillUm: DEFAULT_VIA_DRILL_UM,
  editingViaId: null,
  selectedCopper: null,
  checkResult: null,
  status: 'idle' as RouteStatus,
  errorMessage: null,
};

export const useRouteStore = create<RouteState>((set) => ({
  ...initialState,

  setTool: (tool) => set({ tool, status: 'idle', errorMessage: null }),
  setRouteNet: (routeNetId) => set({ routeNetId, checkResult: null }),
  setRouteLayer: (routeLayer) => set({ routeLayer, checkResult: null }),
  setRouteWidth: (routeWidthUm) => set({ routeWidthUm, checkResult: null }),
  beginRoute: (routeStart) =>
    set({ routeStart, routeVertices: [], routeItems: [], checkResult: null }),
  addVertex: (point) =>
    set((state) => {
      if (state.routeStart) {
        // A current trace is in progress: extend it.
        return { routeVertices: [...state.routeVertices, point], checkResult: null };
      }
      const lastItem = state.routeItems[state.routeItems.length - 1];
      if (lastItem?.kind === 'via') {
        // Resume routing on the other layer from the last via's position.
        return {
          routeStart: { ...lastItem.position },
          routeVertices: [point],
          checkResult: null,
        };
      }
      // Fresh start: place the first point of a new trace.
      return { routeStart: point, routeVertices: [], checkResult: null };
    }),
  placeVia: () =>
    set((state) => {
      if (!state.routeStart) return {};
      const endpoint =
        state.routeVertices.length > 0
          ? state.routeVertices[state.routeVertices.length - 1]!
          : state.routeStart;

      const items: RouteDraftItem[] = [...state.routeItems];
      // Guard against a duplicate via: a bare current trace already sitting on a
      // via at the same point has nothing to route into another via.
      const lastItem = items[items.length - 1];
      if (
        state.routeVertices.length === 0 &&
        lastItem?.kind === 'via' &&
        lastItem.position.x_um === state.routeStart.x_um &&
        lastItem.position.y_um === state.routeStart.y_um
      ) {
        return {};
      }
      // Complete the current trace only when it has at least one vertex (a bare
      // start has no path, so it places just the via at that start point).
      if (state.routeVertices.length >= 1) {
        items.push({
          kind: 'trace',
          id: `trace_${newUuid()}`,
          layer: state.routeLayer,
          widthUm: state.routeWidthUm,
          start: { ...state.routeStart },
          vertices: [...state.routeVertices],
        });
      }
      items.push({
        kind: 'via',
        id: `via_${newUuid()}`,
        position: { ...endpoint },
        diameterUm: state.viaDiameterUm,
        drillUm: state.viaDrillUm,
      });

      return {
        routeItems: items,
        routeStart: { ...endpoint },
        routeVertices: [],
        routeLayer: state.routeLayer === 'F.Cu' ? 'B.Cu' : 'F.Cu',
        checkResult: null,
      };
    }),
  finishRoute: () =>
    set((state) => {
      const items: RouteDraftItem[] = [...state.routeItems];
      if (state.routeStart && state.routeVertices.length >= 1) {
        items.push({
          kind: 'trace',
          id: `trace_${newUuid()}`,
          layer: state.routeLayer,
          widthUm: state.routeWidthUm,
          start: { ...state.routeStart },
          vertices: [...state.routeVertices],
        });
      }
      return { routeItems: items, routeStart: null, routeVertices: [], checkResult: null };
    }),
  undo: () =>
    set((state) => {
      // 1. A current trace with vertices: drop the last vertex.
      if (state.routeStart && state.routeVertices.length > 0) {
        return {
          routeVertices: state.routeVertices.slice(0, -1),
          checkResult: null,
        };
      }
      // 2. A bare current trace (start set, no vertices): remove it, then unwind
      //    any trailing via and restore the trace before it as the current one.
      if (state.routeStart) {
        const items: RouteDraftItem[] = [...state.routeItems];
        const last = items[items.length - 1];
        if (last?.kind === 'via') {
          items.pop();
          const prev = items[items.length - 1];
          if (prev?.kind === 'trace') {
            items.pop();
            return {
              routeItems: items,
              routeStart: { ...prev.start },
              routeVertices: [...prev.vertices],
              routeLayer: prev.layer,
              checkResult: null,
            };
          }
        }
        return {
          routeItems: items,
          routeStart: null,
          routeVertices: [],
          checkResult: null,
        };
      }
      // 3. No current trace: reopen the last completed item so it can be edited.
      const items: RouteDraftItem[] = [...state.routeItems];
      const last = items.pop();
      if (!last) return {};
      if (last.kind === 'trace') {
        return {
          routeItems: items,
          routeStart: { ...last.start },
          routeVertices: [...last.vertices],
          routeLayer: last.layer,
          checkResult: null,
        };
      }
      // Last is a via: also pop the preceding trace and reopen it.
      const prev = items.pop();
      if (prev?.kind === 'trace') {
        return {
          routeItems: items,
          routeStart: { ...prev.start },
          routeVertices: [...prev.vertices],
          routeLayer: prev.layer,
          checkResult: null,
        };
      }
      return { routeItems: items, routeStart: null, routeVertices: [], checkResult: null };
    }),
  clearRoute: () =>
    set({
      routeStart: null,
      routeVertices: [],
      routeItems: [],
      editingTraceId: null,
      checkResult: null,
      status: 'idle',
      errorMessage: null,
    }),
  beginEditTrace: (editingTraceId, routeStart, routeVertices) =>
    set({ editingTraceId, routeStart, routeVertices, routeItems: [], checkResult: null }),
  setViaPosition: (viaPosition) => set({ viaPosition, checkResult: null }),
  setViaSizes: (viaDiameterUm, viaDrillUm) => set({ viaDiameterUm, viaDrillUm, checkResult: null }),
  beginEditVia: (editingViaId, viaPosition) =>
    set({ editingViaId, viaPosition, checkResult: null }),
  clearVia: () =>
    set({
      viaPosition: null,
      editingViaId: null,
      checkResult: null,
      status: 'idle',
      errorMessage: null,
    }),
  setSelectedCopper: (selectedCopper) => set({ selectedCopper }),
  setCheckResult: (checkResult) => set({ checkResult }),
  setStatus: (status) => set({ status }),
  setError: (errorMessage) => set({ errorMessage }),
  reset: () => set({ ...initialState }),
}));
