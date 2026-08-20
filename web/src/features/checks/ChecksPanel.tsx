import type { Diagnostic } from '../../api/wire';
import type { RevisionBundle } from '../../api/revision-bundle';
import { useEditorStore } from '../../state/editor-store';
import type { CheckStatusFilter } from '../../state/editor-store';

interface ChecksPanelProps {
  readonly bundle: RevisionBundle | null;
}

const FILTERS: ReadonlyArray<{ value: CheckStatusFilter; label: string }> = [
  { value: 'all', label: 'All' },
  { value: 'error', label: 'Errors' },
  { value: 'warning', label: 'Warnings' },
];

/**
 * Read-only checks panel: renders the five authoritative sections from /checks
 * (ERC, placement, DRC, route, fab) preserving server order and ids. Filters
 * and focus are presentation-only; statuses are never recomputed here.
 */
export function ChecksPanel({ bundle }: ChecksPanelProps) {
  const filter = useEditorStore((state) => state.checkStatusFilter);
  const setFilter = useEditorStore((state) => state.setCheckStatusFilter);
  const setFocus = useEditorStore((state) => state.setFocus);

  if (!bundle) {
    return <section className="panel">Loading…</section>;
  }
  const checks = bundle.checks;
  if (!checks) {
    return <section className="panel">No checks available</section>;
  }

  const sections = [
    {
      key: 'erc',
      title: 'ERC',
      status: checks.erc.status,
      errors: checks.erc.errors,
      warnings: checks.erc.warnings,
    },
    {
      key: 'placement',
      title: 'Placement',
      status: checks.placement.status,
      errors: checks.placement.errors,
      warnings: checks.placement.warnings,
    },
    {
      key: 'drc',
      title: 'DRC',
      status: checks.drc.status,
      errors: checks.drc.errors,
      warnings: checks.drc.warnings,
    },
    {
      key: 'route',
      title: 'Route',
      status: checks.route.status,
      errors: checks.route.errors,
      warnings: checks.route.warnings,
    },
    {
      key: 'fab',
      title: 'Fab',
      status: checks.fab.status,
      errors: checks.fab.errors,
      warnings: checks.fab.warnings,
    },
  ];

  const focus = (diagnostic: Diagnostic) => {
    if (diagnostic.location) {
      setFocus(diagnostic.id, { xUm: diagnostic.location.x_um, yUm: diagnostic.location.y_um });
    } else {
      setFocus(diagnostic.id, null);
    }
  };

  return (
    <section className="panel" aria-label="Checks">
      <h2>Checks</h2>
      <div className="checks-filter" role="group" aria-label="Status filter">
        {FILTERS.map((entry) => (
          <button
            key={entry.value}
            type="button"
            aria-pressed={filter === entry.value}
            onClick={() => setFilter(entry.value)}
          >
            {entry.label}
          </button>
        ))}
      </div>
      {sections.map((section) => (
        <CheckSectionView
          key={section.key}
          title={section.title}
          status={section.status}
          errors={section.errors}
          warnings={section.warnings}
          filter={filter}
          onFocus={focus}
        />
      ))}
    </section>
  );
}

interface CheckSectionViewProps {
  readonly title: string;
  readonly status: string;
  readonly errors: readonly Diagnostic[];
  readonly warnings: readonly Diagnostic[];
  readonly filter: CheckStatusFilter;
  readonly onFocus: (diagnostic: Diagnostic) => void;
}

function CheckSectionView({
  title,
  status,
  errors,
  warnings,
  filter,
  onFocus,
}: CheckSectionViewProps) {
  const diagnostics =
    filter === 'error' ? errors : filter === 'warning' ? warnings : [...errors, ...warnings];

  return (
    <div className="check-section">
      <div className="check-section__header">
        <h3>{title}</h3>
        <StatusBadge status={status} />
      </div>
      {diagnostics.length === 0 ? (
        <div className="check-section__empty">
          No {filter === 'all' ? 'diagnostics' : filter + 's'}
        </div>
      ) : (
        <ul className="check-section__list">
          {diagnostics.map((diagnostic) => (
            <li
              key={diagnostic.id}
              className={diagnostic.location ? 'diagnostic' : 'diagnostic diagnostic--unlocated'}
            >
              <div className="diagnostic__head">
                <code>{diagnostic.code}</code>
                <button
                  type="button"
                  onClick={() => onFocus(diagnostic)}
                  disabled={!diagnostic.location}
                  title={diagnostic.location ? 'Focus on board' : 'No location'}
                >
                  Focus
                </button>
              </div>
              <div className="diagnostic__message">{diagnostic.message}</div>
              {diagnostic.measurements.length > 0 ? (
                <div className="diagnostic__measurements">
                  {diagnostic.measurements
                    .map(
                      (measurement) =>
                        `${measurement.name}: ${measurement.value} ${measurement.unit}`,
                    )
                    .join(', ')}
                </div>
              ) : null}
              {diagnostic.objects.length > 0 ? (
                <div className="diagnostic__objects">{diagnostic.objects.join(', ')}</div>
              ) : null}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function StatusBadge({ status }: { readonly status: string }) {
  return <span className={`status-badge status-badge--${status}`}>{status}</span>;
}
