import { useState } from 'react';
import { NavLink } from 'react-router-dom';
import { useEditorStore } from '../state/editor-store';
import type { PanelId } from '../state/editor-store';
import { ApiError } from '../api/errors';
import { downloadExport } from '../api/exports';
import type { ExportKind } from '../api/exports';
import { RevisionBadge } from './RevisionBadge';
import { ErrorNotice } from './ErrorNotice';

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

const EXPORTS: ReadonlyArray<{ kind: ExportKind; label: string }> = [
  { kind: 'bom', label: 'BOM' },
  { kind: 'cpl', label: 'CPL' },
  { kind: 'gerber', label: 'Gerber' },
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

  const [exporting, setExporting] = useState<ExportKind | null>(null);
  const [exportError, setExportError] = useState<string | null>(null);

  const onExport = async (kind: ExportKind) => {
    setExporting(kind);
    setExportError(null);
    try {
      await downloadExport(projectId, kind);
    } catch (error) {
      setExportError(exportMessage(error));
    } finally {
      setExporting(null);
    }
  };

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
        {EXPORTS.map((entry) => (
          <button
            key={entry.kind}
            type="button"
            disabled={exporting !== null}
            onClick={() => void onExport(entry.kind)}
          >
            {exporting === entry.kind ? '…' : entry.label}
          </button>
        ))}
      </div>

      {exportError ? <ErrorNotice message="Export failed" detail={exportError} /> : null}
    </header>
  );
}

function exportMessage(error: unknown): string {
  if (error instanceof ApiError) {
    const diagnostics = error.problem.diagnostics;
    if (diagnostics.length > 0) {
      const lines = diagnostics.map(
        (d) =>
          `${d.code}: ${d.message}${d.measurements.length ? ` (${d.measurements.map((m) => `${m.name}=${m.value}${m.unit}`).join(', ')})` : ''}`,
      );
      return `Not manufacturable.\n${lines.join('\n')}`;
    }
    return error.problem.message;
  }
  return error instanceof Error ? error.message : String(error);
}
