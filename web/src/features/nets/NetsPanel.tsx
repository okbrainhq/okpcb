import { useNetConnectivityQuery } from '../../api/queries';
import type { RevisionBundle } from '../../api/revision-bundle';
import type { ConnectivityResponse } from '../../api/wire';
import { useEditorStore } from '../../state/editor-store';

interface NetsPanelProps {
  readonly projectId: string;
  readonly bundle: RevisionBundle | null;
}

/** Read-only nets panel: /nets list plus per-net connectivity on selection. */
export function NetsPanel({ projectId, bundle }: NetsPanelProps) {
  const selectedNetId = useEditorStore((state) => state.selectedNetId);
  const setSelectedNetId = useEditorStore((state) => state.setSelectedNetId);
  const connectivity = useNetConnectivityQuery(projectId, selectedNetId);

  if (!bundle) {
    return <section className="panel">Loading…</section>;
  }

  const nets = bundle.nets?.nets ?? [];
  const netClasses = new Map(
    (bundle.nets?.net_classes ?? []).map((netClass) => [netClass.id, netClass] as const),
  );

  return (
    <section className="panel" aria-label={`Nets (${nets.length})`}>
      <h2>Nets ({nets.length})</h2>
      <ul className="panel__list">
        {nets.map((net) => {
          const selected = net.id === selectedNetId;
          const netClass = netClasses.get(net.net_class_id);
          return (
            <li key={net.id} className={selected ? 'panel__item is-selected' : 'panel__item'}>
              <button
                type="button"
                className="panel__row"
                aria-pressed={selected}
                onClick={() => setSelectedNetId(selected ? null : net.id)}
              >
                <strong>{net.name}</strong>
                <span>{net.pins.length} pins</span>
              </button>
              <div className="panel__meta">
                <code>{net.net_class_id}</code>
                {netClass ? (
                  <span>
                    {netClass.track_width_um} µm / {netClass.clearance_um} µm
                  </span>
                ) : null}
              </div>
            </li>
          );
        })}
      </ul>
      {selectedNetId ? (
        <ConnectivityDetail
          data={connectivity.data}
          isPending={connectivity.isPending}
          error={connectivity.error}
        />
      ) : null}
    </section>
  );
}

interface ConnectivityDetailProps {
  readonly data: ConnectivityResponse | undefined;
  readonly isPending: boolean;
  readonly error: Error | null;
}

function ConnectivityDetail({ data, isPending, error }: ConnectivityDetailProps) {
  if (isPending) return <div className="connectivity">Loading connectivity…</div>;
  if (error) return <div className="connectivity">Connectivity unavailable</div>;
  if (!data) return null;
  return (
    <div className="connectivity" aria-label="Connectivity">
      <div>Complete: {data.complete ? 'yes' : 'no'}</div>
      <div>Components: {data.components.length}</div>
      <div>Remaining endpoints: {data.remaining_endpoints.length}</div>
      <div>Shorts: {data.shorts.length}</div>
    </div>
  );
}
