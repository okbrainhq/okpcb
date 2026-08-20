import { useOutletContext } from 'react-router-dom';
import type { BundleContextValue } from '../projects/bundle';
import { SvgProjection } from '../../render/SvgProjection';
import { resolveSvgSelection } from '../../render/selection';
import { useEditorStore } from '../../state/editor-store';
import { ErrorNotice } from '../../components/ErrorNotice';

export function WiringView() {
  const { projectId, result, isPending } = useOutletContext<BundleContextValue>();

  const setHovered = useEditorStore((state) => state.setHovered);
  const setSelectedPartId = useEditorStore((state) => state.setSelectedPartId);
  const setSelectedNetId = useEditorStore((state) => state.setSelectedNetId);

  if (isPending) {
    return <div className="wiring-view__status">Loading wiring…</div>;
  }
  if (!result || !result.bundle) {
    return <ErrorNotice message="Failed to load coherent wiring" />;
  }

  const bundle = result.bundle;
  const wiringSvg = bundle.wiringSvg;

  const onClick = (event: React.MouseEvent<HTMLDivElement>) => {
    const selection = resolveSvgSelection(event.target);
    setSelectedPartId(selection.partId);
    setSelectedNetId(selection.netId);
  };

  return (
    <div className="wiring-view">
      {result.status === 'stale' ? (
        <div className="stale-banner" role="status">
          Showing the last coherent revision (read-only).
        </div>
      ) : null}
      {wiringSvg ? (
        <div
          className="wiring-canvas"
          onPointerOver={(event) => setHovered(resolveSvgSelection(event.target).ref)}
          onPointerOut={() => setHovered(null)}
          onClick={onClick}
        >
          <SvgProjection
            text={wiringSvg}
            projectId={projectId}
            revision={bundle.revision}
            label="Wiring projection"
          />
        </div>
      ) : (
        <ErrorNotice message="No wiring projection available" />
      )}
    </div>
  );
}
