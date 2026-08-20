// Ephemeral UI state only (phase8 §5). Nothing here ever persists to the API or
// enters project history: it is pan/zoom, layer visibility, hover/selection,
// panel choice, and presentation-only filters. Project data lives exclusively
// in the TanStack Query cache as copies of server projections.

import { create } from 'zustand';

export type PanelId = 'parts' | 'nets' | 'checks' | null;

export type CheckStatusFilter = 'all' | 'error' | 'warning';

export interface PanState {
  readonly x: number;
  readonly y: number;
}

export interface FocusPoint {
  readonly xUm: number;
  readonly yUm: number;
}

interface EditorState {
  // Viewport (ephemeral; zoom=1 / pan=(0,0) means fit-to-board).
  zoom: number;
  pan: PanState;
  setZoom(this: void, zoom: number): void;
  setPan(this: void, pan: PanState): void;
  resetViewport(this: void): void;

  // Layer visibility (ephemeral; key = layer name or special group id).
  hiddenLayers: Record<string, boolean>;
  toggleLayer(this: void, layer: string): void;

  // Hover/selection (ephemeral highlight; never rewritten into the SVG).
  hoveredRef: string | null;
  setHovered(this: void, ref: string | null): void;

  // Diagnostic focus (from the Checks panel): a server object ref plus the
  // server-provided location, used only to draw a non-authoritative overlay.
  focusedRef: string | null;
  focusedPoint: FocusPoint | null;
  setFocus(this: void, ref: string | null, point: FocusPoint | null): void;

  // Panel + presentation filters.
  activePanel: PanelId;
  setActivePanel(this: void, panel: PanelId): void;
  checkStatusFilter: CheckStatusFilter;
  setCheckStatusFilter(this: void, filter: CheckStatusFilter): void;

  // Selection of a net/part for read-only inspection.
  selectedNetId: string | null;
  setSelectedNetId(this: void, id: string | null): void;
  selectedPartId: string | null;
  setSelectedPartId(this: void, id: string | null): void;

  reset(this: void): void;
}

interface InitialState {
  zoom: number;
  pan: PanState;
  hiddenLayers: Record<string, boolean>;
  hoveredRef: string | null;
  focusedRef: string | null;
  focusedPoint: FocusPoint | null;
  activePanel: PanelId;
  checkStatusFilter: CheckStatusFilter;
  selectedNetId: string | null;
  selectedPartId: string | null;
}

const initialState: InitialState = {
  zoom: 1,
  pan: { x: 0, y: 0 },
  hiddenLayers: {},
  hoveredRef: null,
  focusedRef: null,
  focusedPoint: null,
  activePanel: null,
  checkStatusFilter: 'all',
  selectedNetId: null,
  selectedPartId: null,
};

export const useEditorStore = create<EditorState>((set) => ({
  ...initialState,

  setZoom: (zoom) => set({ zoom }),
  setPan: (pan) => set({ pan }),
  resetViewport: () => set({ zoom: 1, pan: { x: 0, y: 0 } }),

  toggleLayer: (layer) =>
    set((state) => ({
      hiddenLayers: {
        ...state.hiddenLayers,
        [layer]: state.hiddenLayers[layer] !== true,
      },
    })),

  setHovered: (hoveredRef) => set({ hoveredRef }),
  setFocus: (focusedRef, focusedPoint) => set({ focusedRef, focusedPoint }),
  setActivePanel: (activePanel) => set({ activePanel }),
  setCheckStatusFilter: (checkStatusFilter) => set({ checkStatusFilter }),
  setSelectedNetId: (selectedNetId) => set({ selectedNetId }),
  setSelectedPartId: (selectedPartId) => set({ selectedPartId }),

  reset: () => set({ ...initialState }),
}));
