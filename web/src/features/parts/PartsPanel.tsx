import { useCallback, useMemo, useState } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { queryKeys } from '../../api/queries';
import { apiOpsTransport } from '../../api/mutations';
import { freezeEnvelope, commitEnvelope } from '../../operations/submit';
import { newOpId } from '../../operations/op-id';
import { sessionAuthor } from '../../operations/lease-session';
import { flipPart, movePart, rotatePart, unplacePart } from '../../operations/builders';
import type { RevisionBundle } from '../../api/revision-bundle';
import type { Operation, Placement } from '../../api/wire';
import { formatAngleMdeg, formatMm } from '../../render/format';
import { useEditorStore } from '../../state/editor-store';
import { BOARD_VIEW_RESOURCES } from '../projects/bundle';

interface PartsPanelProps {
  readonly projectId: string;
  readonly bundle: RevisionBundle | null;
}

/** Parts panel: /parts joined with /board placements, plus a placement inspector. */
export function PartsPanel({ projectId, bundle }: PartsPanelProps) {
  const selectedPartId = useEditorStore((state) => state.selectedPartId);
  const setSelectedPartId = useEditorStore((state) => state.setSelectedPartId);

  if (!bundle) {
    return <section className="panel">Loading…</section>;
  }

  const parts = bundle.parts?.parts ?? [];
  const placements = new Map(
    (bundle.board?.board.placements ?? []).map(
      (placement) => [placement.part_id, placement] as const,
    ),
  );

  return (
    <section className="panel" aria-label={`Parts (${parts.length})`}>
      <h2>Parts ({parts.length})</h2>
      <ul className="panel__list">
        {parts.map((part) => {
          const placement = placements.get(part.id);
          const selected = part.id === selectedPartId;
          return (
            <li key={part.id} className={selected ? 'panel__item is-selected' : 'panel__item'}>
              <button
                type="button"
                className="panel__row"
                aria-pressed={selected}
                onClick={() => setSelectedPartId(selected ? null : part.id)}
              >
                <strong>{part.reference}</strong>
                <span>{part.value}</span>
              </button>
              <div className="panel__meta">
                <code>
                  {part.part_type.id}@{part.part_type.version}
                </code>
                <span className="panel__digest" title={part.part_type.digest}>
                  {part.part_type.digest.slice(0, 16)}…
                </span>
              </div>
              {placement ? (
                <div className="panel__placement">
                  {placement.side} · ({formatMm(placement.position.x_um)},{' '}
                  {formatMm(placement.position.y_um)}) · {formatAngleMdeg(placement.rotation_mdeg)}
                </div>
              ) : (
                <div className="panel__placement">unplaced</div>
              )}
            </li>
          );
        })}
      </ul>

      {selectedPartId ? (
        <PlacementInspector
          key={selectedPartId}
          projectId={projectId}
          revision={bundle.revision}
          placement={placements.get(selectedPartId) ?? null}
        />
      ) : null}

      <div className="panel__footer">
        <code>{projectId}</code>
      </div>
    </section>
  );
}

interface PlacementInspectorProps {
  readonly projectId: string;
  readonly revision: number;
  readonly placement: Placement | null;
}

function PlacementInspector({ projectId, revision, placement }: PlacementInspectorProps) {
  const queryClient = useQueryClient();
  const author = useMemo(() => sessionAuthor(), []);
  const [xUm, setXUm] = useState(String(placement?.position.x_um ?? 0));
  const [yUm, setYUm] = useState(String(placement?.position.y_um ?? 0));
  const [rotationMdeg, setRotationMdeg] = useState(String(placement?.rotation_mdeg ?? 0));
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const commitOp = useCallback(
    async (operation: Operation) => {
      setBusy(true);
      setError(null);
      const envelope = freezeEnvelope({
        opId: newOpId(),
        author,
        expectedRevision: revision,
        strictDrc: false,
        operations: [operation],
      });
      const outcome = await commitEnvelope({ projectId, transport: apiOpsTransport }, envelope);
      setBusy(false);
      if (outcome.status === 'committed') {
        await queryClient.invalidateQueries({
          queryKey: queryKeys.revisionBundle(projectId, [...BOARD_VIEW_RESOURCES]),
        });
      } else if (outcome.status === 'revision_conflict') {
        setError('Revision conflict — the board changed; reselect the part and retry.');
      } else {
        setError(outcome.problem.message);
      }
    },
    [projectId, revision, author, queryClient],
  );

  if (!placement) {
    return <div className="placement-inspector">This part is unplaced.</div>;
  }

  const onMove = () => {
    const x = Number(xUm);
    const y = Number(yUm);
    if (!Number.isSafeInteger(x) || !Number.isSafeInteger(y)) {
      setError('X/Y must be integer micrometres.');
      return;
    }
    void commitOp(movePart(placement.part_id, { x_um: x, y_um: y }));
  };

  const onRotate = () => {
    const mdeg = Number(rotationMdeg);
    if (!Number.isSafeInteger(mdeg)) {
      setError('Rotation must be integer millidegrees.');
      return;
    }
    void commitOp(rotatePart(placement.part_id, mdeg));
  };

  const onFlip = () => {
    void commitOp(flipPart(placement.part_id, placement.side === 'F' ? 'B' : 'F'));
  };

  const onUnplace = () => {
    void commitOp(unplacePart(placement.part_id));
  };

  return (
    <div className="placement-inspector" aria-label="Placement inspector">
      <h3>Placement</h3>
      <label>
        X µm
        <input type="number" step={100} value={xUm} onChange={(e) => setXUm(e.target.value)} />
      </label>
      <label>
        Y µm
        <input type="number" step={100} value={yUm} onChange={(e) => setYUm(e.target.value)} />
      </label>
      <button type="button" disabled={busy} onClick={onMove}>
        Move
      </button>

      <label>
        Rotation mdeg
        <input
          type="number"
          step={1000}
          value={rotationMdeg}
          onChange={(e) => setRotationMdeg(e.target.value)}
        />
      </label>
      <button type="button" disabled={busy} onClick={onRotate}>
        Rotate
      </button>

      <button type="button" disabled={busy} onClick={onFlip}>
        Flip to {placement.side === 'F' ? 'B' : 'F'}
      </button>
      <button type="button" disabled={busy} onClick={onUnplace}>
        Unplace
      </button>

      {error ? (
        <div className="placement-inspector__error" role="alert">
          {error}
        </div>
      ) : null}
    </div>
  );
}
