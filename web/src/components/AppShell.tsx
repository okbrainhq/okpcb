import { useEffect } from 'react';
import { Navigate, Outlet, useLocation, useParams } from 'react-router-dom';
import { useLeaseQuery, useRevisionBundleQuery } from '../api/queries';
import { useEditorStore } from '../state/editor-store';
import { ProjectHeader } from './ProjectHeader';
import { PartsPanel } from '../features/parts/PartsPanel';
import { NetsPanel } from '../features/nets/NetsPanel';
import { ChecksPanel } from '../features/checks/ChecksPanel';
import { BOARD_VIEW_RESOURCES, WIRING_VIEW_RESOURCES } from '../features/projects/bundle';
import type { BundleContextValue } from '../features/projects/bundle';

export function AppShell() {
  const { projectId } = useParams();
  const location = useLocation();
  const reset = useEditorStore((state) => state.reset);

  const isWiring = location.pathname.endsWith('/wiring');
  const resources = isWiring ? WIRING_VIEW_RESOURCES : BOARD_VIEW_RESOURCES;

  const bundleQuery = useRevisionBundleQuery(projectId ?? '', resources);
  const leaseQuery = useLeaseQuery(projectId ?? '');

  // Ephemeral state is per-project; reset it whenever the project changes.
  useEffect(() => {
    reset();
  }, [projectId, reset]);

  if (!projectId) {
    return <Navigate to="/projects/new" replace />;
  }

  const result = bundleQuery.data;
  const snapshot = result?.bundle?.snapshot ?? null;
  const stale = result?.status === 'stale';
  const leaseOwner = leaseQuery.data?.author ?? null;

  const context: BundleContextValue = {
    projectId,
    result,
    isPending: bundleQuery.isPending,
  };

  return (
    <div className="app-shell">
      <ProjectHeader
        projectId={projectId}
        name={snapshot?.name}
        revision={snapshot?.revision ?? null}
        stale={stale}
        leaseOwner={leaseOwner}
      />
      <div className="app-shell__body">
        <main className="app-shell__main">
          <Outlet context={context} />
        </main>
        <aside className="app-shell__panel">
          <Panels projectId={projectId} result={result} isPending={bundleQuery.isPending} />
        </aside>
      </div>
    </div>
  );
}

interface PanelsProps {
  readonly projectId: string;
  readonly result: ReturnType<typeof useRevisionBundleQuery>['data'];
  readonly isPending: boolean;
}

function Panels({ projectId, result, isPending }: PanelsProps) {
  const activePanel = useEditorStore((state) => state.activePanel);
  if (activePanel === 'parts') {
    return <PartsPanel projectId={projectId} bundle={result?.bundle ?? null} />;
  }
  if (activePanel === 'nets') {
    return <NetsPanel projectId={projectId} bundle={result?.bundle ?? null} />;
  }
  if (activePanel === 'checks') {
    return <ChecksPanel bundle={result?.bundle ?? null} />;
  }
  return isPending ? <div className="panel-placeholder">Loading…</div> : null;
}
