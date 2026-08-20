import { useCallback, useMemo, useState } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { queryKeys } from '../../api/queries';
import { apiOpsTransport } from '../../api/mutations';
import { ApiError } from '../../api/errors';
import { freezeEnvelope } from '../../operations/submit';
import { newOpId, newUuid } from '../../operations/op-id';
import { removeTrace, removeVia } from '../../operations/builders';
import { sessionAuthor } from '../../operations/lease-session';
import type { RevisionBundle } from '../../api/revision-bundle';
import type { CandidateCheckRequest, Operation } from '../../api/wire';
import { commitCopperPlan, checkCopperPlan, prepareCopperCommit } from './route-commit';
import type { CopperCommitPlan, CopperLayer, RouteDraftItem } from './route-draft';
import {
  planRouteDraftCommit,
  planViaCommit,
  traceStartAndVertices,
  viaFromDraft,
} from './route-draft';
import { useRouteStore } from './route-store';
import type { RouteState } from './route-store';
import { useRouteLease } from './use-route-lease';

interface RouteToolProps {
  readonly projectId: string;
  readonly revision: number;
  readonly bundle: RevisionBundle;
}

interface Pending {
  readonly plan: CopperCommitPlan;
  readonly envelope: ReturnType<typeof freezeEnvelope>;
  readonly checkRequest: CandidateCheckRequest;
  /** Draft signature captured at check time, used to detect a stale plan. */
  readonly signature: string;
}

/**
 * A stable signature of everything that shapes the committed plan, deliberately
 * excluding the generated object ids (which are assigned once per check). Two
 * drafts with the same geometry/net/layer/width share a signature; any edit
 * changes it, so a stale checked plan can be detected without an effect.
 */
function draftSignature(state: RouteState): string {
  return JSON.stringify([
    state.tool,
    state.routeNetId,
    state.routeLayer,
    state.routeWidthUm,
    state.routeStart,
    state.routeVertices,
    state.routeItems.map((item) =>
      item.kind === 'trace'
        ? ['trace', item.layer, item.widthUm, item.start, item.vertices]
        : ['via', item.position, item.diameterUm, item.drillUm],
    ),
    state.editingTraceId,
    state.viaPosition,
    state.viaDiameterUm,
    state.viaDrillUm,
    state.editingViaId,
  ]);
}

/**
 * The human routing toolbar: net/layer/width selection, vertex placement via the
 * board canvas, an advisory candidate check, and a single /ops commit. Editing
 * and deleting existing traces/vias is driven from the selection made on the
 * board. All legality comes from the kernel, never the client.
 */
export function RouteTool({ projectId, revision, bundle }: RouteToolProps) {
  const queryClient = useQueryClient();
  const store = useRouteStore();

  const [strictDrc, setStrictDrc] = useState(false);
  const [pending, setPending] = useState<Pending | null>(null);
  const [conflictRevision, setConflictRevision] = useState<number | null>(null);

  const active = store.tool !== 'select';
  useRouteLease(projectId, active);

  const nets = useMemo(() => bundle.nets?.nets ?? [], [bundle.nets?.nets]);
  const netClasses = useMemo(
    () => new Map((bundle.nets?.net_classes ?? []).map((nc) => [nc.id, nc] as const)),
    [bundle.nets?.net_classes],
  );

  const author = useMemo(() => sessionAuthor(), []);

  const selectNet = useCallback(
    (netId: string | null) => {
      store.setRouteNet(netId);
      if (netId) {
        const net = nets.find((n) => n.id === netId);
        const nc = net ? netClasses.get(net.net_class_id) : undefined;
        if (nc) {
          store.setRouteWidth(nc.track_width_um);
          store.setViaSizes(nc.via_diameter_um, nc.via_drill_um);
        }
      }
    },
    [store, nets, netClasses],
  );

  const selectLayer = useCallback(
    (layer: CopperLayer) => {
      if (layer === store.routeLayer) return;
      // KiCad-style: switching layer while a trace is in progress inserts a via
      // at the endpoint and continues on the other layer.
      if (store.routeStart && store.routeVertices.length >= 1) store.placeVia();
      store.setRouteLayer(layer);
    },
    [store],
  );

  const buildPlan = useCallback((): CopperCommitPlan | null => {
    if (store.tool === 'route') {
      if (!store.routeNetId) return null;
      const items: RouteDraftItem[] = [...store.routeItems];
      const currentStart = store.routeStart;
      if (currentStart && store.routeVertices.length >= 1) {
        items.push({
          kind: 'trace',
          id: store.editingTraceId ?? `trace_${newUuid()}`,
          layer: store.routeLayer,
          widthUm: store.routeWidthUm,
          start: currentStart,
          vertices: store.routeVertices,
        });
      }
      // A valid plan requires at least one trace segment with >=1 vertex.
      const hasTrace = items.some((item) => item.kind === 'trace' && item.vertices.length >= 1);
      if (!hasTrace) return null;
      return planRouteDraftCommit({
        items,
        netId: store.routeNetId,
        editingTraceId: store.editingTraceId,
      });
    }
    if (store.tool === 'via') {
      if (!store.routeNetId || !store.viaPosition) return null;
      const via = viaFromDraft({
        id: store.editingViaId ?? `via_${newUuid()}`,
        netId: store.routeNetId,
        position: store.viaPosition,
        diameterUm: store.viaDiameterUm,
        drillUm: store.viaDrillUm,
      });
      return planViaCommit({ via, editingViaId: store.editingViaId });
    }
    return null;
  }, [store]);

  const onCheck = useCallback(async () => {
    const plan = buildPlan();
    if (!plan) return;
    const prepared = prepareCopperCommit({
      projectId,
      author,
      expectedRevision: revision,
      strictDrc,
      plan,
    });
    setPending({ ...prepared, signature: draftSignature(store) });
    setConflictRevision(null);
    store.setStatus('checking');
    store.setError(null);
    try {
      const result = await checkCopperPlan(projectId, prepared.checkRequest);
      store.setCheckResult(result);
      store.setStatus('idle');
    } catch (error) {
      store.setCheckResult(null);
      store.setStatus('error');
      store.setError(errorMessage(error));
    }
  }, [buildPlan, projectId, author, revision, strictDrc, store]);

  const commit = useCallback(async () => {
    if (!pending) return;
    setConflictRevision(null);
    store.setStatus('committing');
    store.setError(null);
    const outcome = await commitCopperPlan(
      { projectId, transport: apiOpsTransport },
      pending.envelope,
    );
    if (outcome.status === 'committed') {
      store.setStatus('committed');
      // Never patch the cache optimistically: invalidate and refill from the API.
      await queryClient.invalidateQueries({
        queryKey: queryKeys.revisionBundle(projectId, [
          'board',
          'copper',
          'ratsnest',
          'checks',
          'boardSvg',
          'parts',
          'nets',
        ]),
      });
      store.clearRoute();
      store.clearVia();
      store.setSelectedCopper(null);
      setPending(null);
      store.setStatus('idle');
      return;
    }
    if (outcome.status === 'revision_conflict' && outcome.problem.currentRevision !== null) {
      store.setStatus('error');
      store.setError(
        `Revision conflict: base ${revision}, current ${outcome.problem.currentRevision}. Draft preserved.`,
      );
      setConflictRevision(outcome.problem.currentRevision);
      return;
    }
    store.setStatus('error');
    store.setError(outcomeMessage(outcome));
  }, [pending, projectId, revision, queryClient, store]);

  const reapply = useCallback(async () => {
    if (!pending || conflictRevision === null) return;
    if (pending.signature !== draftSignature(store)) return;
    const envelope = freezeEnvelope({
      opId: newOpId(),
      author,
      expectedRevision: conflictRevision,
      strictDrc,
      operations: [...pending.plan.operations],
    });
    setPending({
      plan: pending.plan,
      envelope,
      checkRequest: pending.checkRequest,
      signature: pending.signature,
    });
    setConflictRevision(null);
    store.setStatus('committing');
    const outcome = await commitCopperPlan({ projectId, transport: apiOpsTransport }, envelope);
    if (outcome.status === 'committed') {
      await queryClient.invalidateQueries({
        queryKey: queryKeys.revisionBundle(projectId, [
          'board',
          'copper',
          'ratsnest',
          'checks',
          'boardSvg',
          'parts',
          'nets',
        ]),
      });
      store.clearRoute();
      store.clearVia();
      setPending(null);
      store.setStatus('idle');
    } else {
      store.setStatus('error');
      store.setError(outcomeMessage(outcome));
    }
  }, [pending, conflictRevision, author, strictDrc, projectId, queryClient, store]);

  const discardDraft = useCallback(() => {
    store.clearRoute();
    store.clearVia();
    store.setSelectedCopper(null);
    store.setCheckResult(null);
    setPending(null);
    setConflictRevision(null);
    store.setError(null);
  }, [store]);

  const deleteSelected = useCallback(async () => {
    const selected = store.selectedCopper;
    if (!selected) return;
    const operation: Operation =
      selected.kind === 'trace' ? removeTrace(selected.id) : removeVia(selected.id);
    const envelope = freezeEnvelope({
      opId: newOpId(),
      author,
      expectedRevision: revision,
      strictDrc,
      operations: [operation],
    });
    store.setStatus('committing');
    const outcome = await commitCopperPlan({ projectId, transport: apiOpsTransport }, envelope);
    if (outcome.status === 'committed') {
      await queryClient.invalidateQueries({
        queryKey: queryKeys.revisionBundle(projectId, [
          'board',
          'copper',
          'ratsnest',
          'checks',
          'boardSvg',
          'parts',
          'nets',
        ]),
      });
      store.setSelectedCopper(null);
      store.setStatus('idle');
    } else {
      store.setStatus('error');
      store.setError(outcomeMessage(outcome));
    }
  }, [store, author, revision, strictDrc, projectId, queryClient]);

  const editSelected = useCallback(() => {
    const selected = store.selectedCopper;
    const copper = bundle.copper?.copper;
    if (!selected || !copper) return;
    if (selected.kind === 'trace') {
      const trace = copper.traces.find((t) => t.id === selected.id);
      if (!trace) return;
      // The polyline editor only supports the two outer copper layers.
      if (trace.layer !== 'F.Cu' && trace.layer !== 'B.Cu') return;
      const decomposed = traceStartAndVertices(trace);
      if (!decomposed) return;
      store.setRouteNet(trace.net_id);
      store.setRouteLayer(trace.layer);
      store.setRouteWidth(trace.width_um);
      store.beginEditTrace(trace.id, decomposed.start, decomposed.vertices);
      store.setTool('route');
    } else {
      const via = copper.vias.find((v) => v.id === selected.id);
      if (!via) return;
      store.setRouteNet(via.net_id);
      store.setViaSizes(via.diameter_um, via.drill_um);
      store.beginEditVia(via.id, via.position);
      store.setTool('via');
    }
    store.setSelectedCopper(null);
  }, [store, bundle.copper?.copper]);

  const draftReady = buildPlan() !== null;
  const draftEmpty = store.routeItems.length === 0 && store.routeStart === null;
  const checking = store.status === 'checking';
  const committing = store.status === 'committing';
  const selected = store.selectedCopper;
  // A checked plan is stale when the draft has changed since the last Check.
  const stale = pending !== null && pending.signature !== draftSignature(store);

  return (
    <section className="route-tool" aria-label="Route tool">
      <div className="route-tool__tools" role="group" aria-label="Tool">
        <button
          type="button"
          aria-pressed={store.tool === 'select'}
          onClick={() => store.setTool('select')}
        >
          Select
        </button>
        <button
          type="button"
          aria-pressed={store.tool === 'route'}
          onClick={() => store.setTool('route')}
        >
          Route
        </button>
        <button
          type="button"
          aria-pressed={store.tool === 'via'}
          onClick={() => store.setTool('via')}
        >
          Via
        </button>
      </div>

      {active ? (
        <div className="route-tool__controls">
          <label>
            Net
            <select
              value={store.routeNetId ?? ''}
              onChange={(event) => selectNet(event.target.value || null)}
            >
              <option value="">— choose net —</option>
              {nets.map((net) => (
                <option key={net.id} value={net.id}>
                  {net.name}
                </option>
              ))}
            </select>
          </label>

          {store.tool === 'route' ? (
            <>
              <div className="route-tool__layer" role="group" aria-label="Layer">
                {(['F.Cu', 'B.Cu'] as const).map((layer) => (
                  <button
                    key={layer}
                    type="button"
                    aria-pressed={store.routeLayer === layer}
                    onClick={() => selectLayer(layer)}
                  >
                    {layer}
                  </button>
                ))}
              </div>
              <label>
                Width µm
                <input
                  type="number"
                  min={1}
                  step={100}
                  value={store.routeWidthUm}
                  onChange={(event) => store.setRouteWidth(Number(event.target.value))}
                />
              </label>
              <button
                type="button"
                disabled={store.routeStart === null}
                onClick={() => store.placeVia()}
              >
                Via
              </button>
              <button type="button" onClick={() => store.finishRoute()}>
                Finish
              </button>
              <button type="button" disabled={draftEmpty} onClick={() => store.undo()}>
                Undo
              </button>
            </>
          ) : (
            <>
              <label>
                Via Ø µm
                <input
                  type="number"
                  min={1}
                  step={50}
                  value={store.viaDiameterUm}
                  onChange={(event) =>
                    store.setViaSizes(Number(event.target.value), store.viaDrillUm)
                  }
                />
              </label>
              <label>
                Drill µm
                <input
                  type="number"
                  min={1}
                  step={50}
                  value={store.viaDrillUm}
                  onChange={(event) =>
                    store.setViaSizes(store.viaDiameterUm, Number(event.target.value))
                  }
                />
              </label>
            </>
          )}

          <label className="route-tool__strict">
            <input
              type="checkbox"
              checked={strictDrc}
              onChange={(event) => setStrictDrc(event.target.checked)}
            />
            strict DRC
          </label>

          <button
            type="button"
            disabled={!draftReady || checking || committing}
            onClick={() => void onCheck()}
          >
            Check
          </button>
          <button
            type="button"
            disabled={!pending || committing || stale}
            onClick={() => void commit()}
          >
            Commit
          </button>
          <button type="button" onClick={discardDraft}>
            Cancel
          </button>
        </div>
      ) : null}

      {selected ? (
        <div className="route-tool__selection">
          <span>
            Selected {selected.kind}: <code>{selected.id}</code>
          </span>
          <button type="button" onClick={editSelected}>
            Edit
          </button>
          <button type="button" disabled={committing} onClick={() => void deleteSelected()}>
            Delete
          </button>
        </div>
      ) : null}

      {store.checkResult ? (
        <div className="route-tool__check" role="status">
          <div>Legal: {store.checkResult.legal ? 'yes' : 'no'}</div>
          <div>Collisions: {store.checkResult.collisions.length}</div>
          {store.checkResult.diagnostics.map((d) => (
            <div key={d.id} className="route-tool__diagnostic">
              <code>{d.code}</code> {d.message}
            </div>
          ))}
        </div>
      ) : null}

      {conflictRevision !== null ? (
        <div className="route-tool__conflict" role="alert">
          <div>
            The project moved to revision {conflictRevision}. Reapply to that revision (new op id)
            or discard the draft.
          </div>
          <button type="button" disabled={stale || committing} onClick={() => void reapply()}>
            Reapply
          </button>
          <button type="button" onClick={discardDraft}>
            Discard
          </button>
        </div>
      ) : null}

      {store.errorMessage ? (
        <div className="route-tool__error" role="alert">
          {store.errorMessage}
        </div>
      ) : null}
    </section>
  );
}

function errorMessage(error: unknown): string {
  if (error instanceof ApiError) return error.problem.message;
  return error instanceof Error ? error.message : String(error);
}

function outcomeMessage(outcome: { status: string; problem: { message: string } }): string {
  if (outcome.status === 'lease_conflict') {
    return 'Another author holds the lease — read-only.';
  }
  if (outcome.status === 'op_id_conflict') {
    return 'Operation id conflict — stopping (client bug or collision).';
  }
  if (outcome.status === 'rejected') {
    return `Rejected: ${outcome.problem.message}`;
  }
  return outcome.problem.message;
}
