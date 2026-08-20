import { NavLink } from 'react-router-dom';
import { useEditorStore } from '../state/editor-store';
import type { PanelId } from '../state/editor-store';
import { RevisionBadge } from './RevisionBadge';

interface ProjectHeaderProps {
  readonly projectId: string;
  readonly name: string | undefined;
  readonly revision: number | null;
  readonly stale: boolean;
  readonly leaseOwner: string | null;
}

const PANELS: ReadonlyArray<{ id: PanelId; label: string }> = [
  { id: 'parts', label: 'Parts' },
  { id: 'nets', label: 'Nets' },
  { id: 'checks', label: 'Checks' },
];

export function ProjectHeader({
  projectId,
  name,
  revision,
  stale,
  leaseOwner,
}: ProjectHeaderProps) {
  const activePanel = useEditorStore((state) => state.activePanel);
  const setActivePanel = useEditorStore((state) => state.setActivePanel);

  return (
    <header className="project-header">
      <div className="project-header__identity">
        <h1 className="project-header__name">{name ?? '…'}</h1>
        <code className="project-header__id">{projectId}</code>
        <RevisionBadge revision={revision} stale={stale} />
        <span className="project-header__lease">
          {leaseOwner ? `lease: ${leaseOwner}` : 'no lease'}
        </span>
      </div>

      <nav className="view-switch" aria-label="View">
        <NavLink
          to={`/projects/${projectId}/board`}
          className={({ isActive }) =>
            isActive ? 'view-switch__item is-active' : 'view-switch__item'
          }
        >
          Board
        </NavLink>
        <NavLink
          to={`/projects/${projectId}/wiring`}
          className={({ isActive }) =>
            isActive ? 'view-switch__item is-active' : 'view-switch__item'
          }
        >
          Wiring
        </NavLink>
      </nav>

      <div className="panel-toggles" role="group" aria-label="Panels">
        {PANELS.map((panel) => (
          <button
            key={panel.id}
            type="button"
            className="panel-toggle"
            aria-pressed={activePanel === panel.id}
            onClick={() => setActivePanel(activePanel === panel.id ? null : panel.id)}
          >
            {panel.label}
          </button>
        ))}
      </div>

      <div className="export-buttons" role="group" aria-label="Exports">
        <button type="button" disabled title="coming in chat B">
          BOM
        </button>
        <button type="button" disabled title="coming in chat B">
          CPL
        </button>
        <button type="button" disabled title="coming in chat B">
          Gerber
        </button>
      </div>
    </header>
  );
}
