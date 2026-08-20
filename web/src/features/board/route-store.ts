// Ephemeral route/via draft state (phase8 §5). Nothing here persists to the
// API or enters project history: it is the in-progress tool choice, net/layer/
// width selection, snapped vertices, via placement, and the last candidate-check
// result. Committed copper lives only in the server projections.

import { create } from 'zustand';
import type { CandidateCheckResponse, PointUm } from '../../api/wire';
import { DEFAULT_VIA_DIAMETER_UM, DEFAULT_VIA_DRILL_UM } from './route-draft';
import type { CopperLayer } from './route-draft';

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
  setRouteNet: (routeNetId) => set({ routeNetId }),
  setRouteLayer: (routeLayer) => set({ routeLayer }),
  setRouteWidth: (routeWidthUm) => set({ routeWidthUm }),
  beginRoute: (routeStart) => set({ routeStart, routeVertices: [], checkResult: null }),
  addVertex: (point) => set((state) => ({ routeVertices: [...state.routeVertices, point] })),
  clearRoute: () =>
    set({
      routeStart: null,
      routeVertices: [],
      editingTraceId: null,
      checkResult: null,
      status: 'idle',
      errorMessage: null,
    }),
  beginEditTrace: (editingTraceId, routeStart, routeVertices) =>
    set({ editingTraceId, routeStart, routeVertices, checkResult: null }),
  setViaPosition: (viaPosition) => set({ viaPosition, checkResult: null }),
  setViaSizes: (viaDiameterUm, viaDrillUm) => set({ viaDiameterUm, viaDrillUm }),
  beginEditVia: (editingViaId, viaPosition) => set({ editingViaId, viaPosition }),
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
