// Pure route/via draft construction (phase8 §7.3). These functions translate a
// user's snapped clicks into exact copper DTOs. They perform no geometry,
// collision, clearance, connectivity, or rules computation — legality is
// established exclusively by the `/copper/candidates/check` endpoint and the
// final `/ops` commit. The same object instance built here is reused unchanged
// in both the candidate check and the committed operation.

import type { components } from '../../api/generated/v1';
import type {
  CandidateCheckRequest,
  CandidateCopper,
  ObjectRef,
  Operation,
  PointUm,
  TraceObject,
  ViaObject,
} from '../../api/wire';
import { addTrace, addVia, updateTrace, updateVia } from '../../operations/builders';

type Schemas = components['schemas'];

export const ROUTE_GRID_UM = 100;
export const DEFAULT_VIA_DIAMETER_UM = 600;
export const DEFAULT_VIA_DRILL_UM = 300;
export type CopperLayer = 'F.Cu' | 'B.Cu';

/**
 * A completed copper trace segment inside a multi-via route draft. It carries
 * its own id, layer, width, start and ordered vertices so the draft can be
 * decomposed into per-layer polylines and replayed into exact `Trace` objects.
 */
export interface RouteTraceSegment {
  readonly kind: 'trace';
  readonly id: string;
  readonly layer: CopperLayer;
  readonly widthUm: number;
  readonly start: PointUm;
  readonly vertices: readonly PointUm[];
}

/**
 * A through-via placed between two trace segments (spanning F.Cu..B.Cu). The
 * via sits at the shared endpoint so the segments on either layer connect.
 */
export interface RouteViaSegment {
  readonly kind: 'via';
  readonly id: string;
  readonly position: PointUm;
  readonly diameterUm: number;
  readonly drillUm: number;
}

/** One element of a multi-via route draft: a trace segment or a via. */
export type RouteDraftItem = RouteTraceSegment | RouteViaSegment;

/** Snap a world coordinate (µm) to the routing grid. */
export function snapToGrid(value: number, grid = ROUTE_GRID_UM): number {
  return Math.round(value / grid) * grid;
}

/** Snap a world point (µm) to the routing grid. */
export function snapPoint(point: { x: number; y: number }, grid = ROUTE_GRID_UM): PointUm {
  return { x_um: snapToGrid(point.x, grid), y_um: snapToGrid(point.y, grid) };
}

export interface TraceDraftInput {
  readonly id: string;
  readonly netId: string;
  readonly layer: CopperLayer;
  readonly widthUm: number;
  readonly start: PointUm;
  /** Ordered intermediate vertices; the path runs start → vertices[0] → … */
  readonly vertices: readonly PointUm[];
}

/** Build a complete `Trace` from a snapped start + ordered vertices. */
export function traceFromDraft(input: TraceDraftInput): TraceObject {
  const points = [input.start, ...input.vertices];
  const path: Schemas['LineOrArcSegment'][] = [];
  for (let i = 1; i < points.length; i += 1) {
    const to = points[i];
    if (to) {
      path.push({ kind: 'line', to: { x_um: to.x_um, y_um: to.y_um } });
    }
  }
  return {
    id: input.id,
    net_id: input.netId,
    layer: input.layer,
    width_um: input.widthUm,
    start: { x_um: input.start.x_um, y_um: input.start.y_um },
    path,
  };
}

export interface ViaDraftInput {
  readonly id: string;
  readonly netId: string;
  readonly position: PointUm;
  readonly diameterUm: number;
  readonly drillUm: number;
}

/** Build a complete through `Via` (spanning F.Cu..B.Cu) from a snapped point. */
export function viaFromDraft(input: ViaDraftInput): ViaObject {
  return {
    id: input.id,
    net_id: input.netId,
    position: { x_um: input.position.x_um, y_um: input.position.y_um },
    diameter_um: input.diameterUm,
    drill_um: input.drillUm,
    span: ['F.Cu', 'B.Cu'],
  };
}

/**
 * A candidate-check request whose `candidates` are the exact copper objects
 * that will later be committed. `ignore_objects` carries the object id being
 * replaced (for an update) so it is excluded from the check.
 */
export function candidateCheckRequest(
  candidates: readonly CandidateCopper[],
  ignoreObjects: readonly ObjectRef[],
  strictRules: boolean,
): CandidateCheckRequest {
  return {
    candidates: [...candidates],
    ignore_objects: [...ignoreObjects],
    strict_rules: strictRules,
  };
}

/**
 * A plan coupling a *batch* of candidate-check objects to their commit
 * operations. Every `candidates[i]` is the *same* object instance as the copper
 * object embedded in `operations[i]`, so the check and the commit can never
 * diverge. A multi-via route commits as a single envelope with several
 * operations, all validated together by one candidate-check call.
 */
export interface CopperCommitPlan {
  readonly candidates: readonly CandidateCopper[];
  readonly operations: readonly Operation[];
  readonly ignoreObjects: readonly ObjectRef[];
}

/**
 * Plan an `add_trace`/`update_trace` commit. The returned `candidate` and the
 * `trace` inside `operation` are the *same* object instance, so the check and
 * the commit can never diverge.
 */
export function planTraceCommit(input: {
  trace: TraceObject;
  editingTraceId: string | null;
}): CopperCommitPlan {
  const operation = input.editingTraceId ? updateTrace(input.trace) : addTrace(input.trace);
  const ignoreObjects = input.editingTraceId ? [input.editingTraceId] : [];
  return { candidates: [input.trace], operations: [operation], ignoreObjects };
}

/** Plan an `add_via`/`update_via` commit (same-instance coupling). */
export function planViaCommit(input: {
  via: ViaObject;
  editingViaId: string | null;
}): CopperCommitPlan {
  const operation = input.editingViaId ? updateVia(input.via) : addVia(input.via);
  const ignoreObjects = input.editingViaId ? [input.editingViaId] : [];
  return { candidates: [input.via], operations: [operation], ignoreObjects };
}

/**
 * Plan a multi-via route commit from an ordered list of draft items. Trace
 * items become `Trace` objects + `add_trace` ops; via items become `Via` objects
 * + `add_via` ops, preserving the draft order so the envelope is one continuous
 * trace → via → trace → … route.
 *
 * When `editingTraceId` is set and the first item is a trace, that trace is
 * planned as an `update_trace` (reusing the edited id) and `ignoreObjects`
 * carries the edited id so the candidate check excludes the object being
 * replaced.
 */
export function planRouteDraftCommit(input: {
  items: readonly RouteDraftItem[];
  netId: string;
  editingTraceId: string | null;
}): CopperCommitPlan {
  const candidates: CandidateCopper[] = [];
  const operations: Operation[] = [];
  const ignoreObjects: ObjectRef[] = [];

  input.items.forEach((item, index) => {
    if (item.kind === 'trace') {
      const trace = traceFromDraft({
        id: item.id,
        netId: input.netId,
        layer: item.layer,
        widthUm: item.widthUm,
        start: item.start,
        vertices: item.vertices,
      });
      const isEdit = index === 0 && input.editingTraceId !== null;
      candidates.push(trace);
      operations.push(isEdit ? updateTrace(trace) : addTrace(trace));
      if (isEdit) ignoreObjects.push(input.editingTraceId as string);
    } else {
      const via = viaFromDraft({
        id: item.id,
        netId: input.netId,
        position: item.position,
        diameterUm: item.diameterUm,
        drillUm: item.drillUm,
      });
      candidates.push(via);
      operations.push(addVia(via));
    }
  });

  return { candidates, operations, ignoreObjects };
}

/**
 * Decompose a trace into its `start` point and ordered line-segment vertices.
 * Returns `null` when the path contains an arc (the polyline editor cannot
 * faithfully round-trip arcs), so such traces are not offered for editing.
 */
export function traceStartAndVertices(
  trace: TraceObject,
): { start: PointUm; vertices: PointUm[] } | null {
  const vertices: PointUm[] = [];
  for (const segment of trace.path) {
    if (segment.kind !== 'line') return null;
    vertices.push({ x_um: segment.to.x_um, y_um: segment.to.y_um });
  }
  return { start: { x_um: trace.start.x_um, y_um: trace.start.y_um }, vertices };
}
