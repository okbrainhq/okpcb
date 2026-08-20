import type { RevisionBundle } from '../../api/revision-bundle';
import { formatAngleMdeg, formatMm } from '../../render/format';
import { useEditorStore } from '../../state/editor-store';

interface PartsPanelProps {
  readonly projectId: string;
  readonly bundle: RevisionBundle | null;
}

/** Read-only parts panel: /parts joined with /board placements by stable id. */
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
      <div className="panel__footer">
        <code>{projectId}</code>
      </div>
    </section>
  );
}
