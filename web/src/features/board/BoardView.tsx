import { useMemo, useRef } from 'react';
import { useOutletContext } from 'react-router-dom';
import type { BundleContextValue } from '../projects/bundle';
import { SvgProjection } from '../../render/SvgProjection';
import { parseSvgRootAttributes } from '../../render/svg-contract';
import { parseViewBox } from '../../render/coordinates';
import type { ViewBox } from '../../render/coordinates';
import { resolveSvgSelection } from '../../render/selection';
import { useEditorStore } from '../../state/editor-store';
import { ErrorNotice } from '../../components/ErrorNotice';
import { LayerPalette } from './LayerPalette';
import { BoardOverlay } from './BoardOverlay';
import { BOARD_LAYERS } from './layers';

interface DragState {
  readonly startX: number;
  readonly startY: number;
  readonly panX: number;
  readonly panY: number;
  moved: boolean;
}

const MIN_ZOOM = 0.1;
const MAX_ZOOM = 20;

function clamp(value: number, lo: number, hi: number): number {
  return Math.min(hi, Math.max(lo, value));
}

export function BoardView() {
  const { projectId, result, isPending } = useOutletContext<BundleContextValue>();

  const zoom = useEditorStore((state) => state.zoom);
  const pan = useEditorStore((state) => state.pan);
  const setZoom = useEditorStore((state) => state.setZoom);
  const setPan = useEditorStore((state) => state.setPan);
  const resetViewport = useEditorStore((state) => state.resetViewport);
  const focusedPoint = useEditorStore((state) => state.focusedPoint);
  const setHovered = useEditorStore((state) => state.setHovered);
  const setSelectedPartId = useEditorStore((state) => state.setSelectedPartId);
  const setSelectedNetId = useEditorStore((state) => state.setSelectedNetId);

  const dragRef = useRef<DragState | null>(null);

  const bundle = result?.bundle ?? null;
  const boardSvg = bundle?.boardSvg ?? null;
  const airwires = bundle?.ratsnest?.airwires ?? [];
  const stale = result?.status === 'stale';

  const viewBox = useMemo<ViewBox | null>(() => {
    if (!boardSvg) return null;
    return parseViewBox(parseSvgRootAttributes(boardSvg).viewBox);
  }, [boardSvg]);

  if (isPending) {
    return <div className="board-view__status">Loading board…</div>;
  }
  if (!result || !bundle) {
    return <ErrorNotice message="Failed to load a coherent board" />;
  }

  const onPointerDown = (event: React.PointerEvent<HTMLDivElement>) => {
    dragRef.current = {
      startX: event.clientX,
      startY: event.clientY,
      panX: pan.x,
      panY: pan.y,
      moved: false,
    };
  };
  const onPointerMove = (event: React.PointerEvent<HTMLDivElement>) => {
    const drag = dragRef.current;
    if (!drag) return;
    const dx = event.clientX - drag.startX;
    const dy = event.clientY - drag.startY;
    if (Math.abs(dx) + Math.abs(dy) > 3) drag.moved = true;
    if (drag.moved) setPan({ x: drag.panX + dx, y: drag.panY + dy });
  };
  const onPointerUp = () => {
    dragRef.current = null;
  };
  const onPointerOver = (event: React.PointerEvent<HTMLDivElement>) => {
    setHovered(resolveSvgSelection(event.target).ref);
  };
  const onPointerOut = () => setHovered(null);
  const onClick = (event: React.MouseEvent<HTMLDivElement>) => {
    if (dragRef.current?.moved) return;
    const selection = resolveSvgSelection(event.target);
    setSelectedPartId(selection.partId);
    setSelectedNetId(selection.netId);
  };

  return (
    <div className="board-view">
      {stale ? (
        <div className="stale-banner" role="status">
          Showing the last coherent revision (read-only).
        </div>
      ) : null}

      <div className="board-view__toolbar" role="toolbar" aria-label="Viewport">
        <button type="button" onClick={() => setZoom(clamp(zoom * 1.2, MIN_ZOOM, MAX_ZOOM))}>
          Zoom in
        </button>
        <button type="button" onClick={() => setZoom(clamp(zoom / 1.2, MIN_ZOOM, MAX_ZOOM))}>
          Zoom out
        </button>
        <button type="button" onClick={resetViewport}>
          Fit
        </button>
      </div>

      <div className="board-view__layout">
        {boardSvg ? (
          <div
            className="board-canvas"
            onPointerDown={onPointerDown}
            onPointerMove={onPointerMove}
            onPointerUp={onPointerUp}
            onPointerOver={onPointerOver}
            onPointerOut={onPointerOut}
            onClick={onClick}
          >
            <div
              className="board-canvas__inner"
              style={{ transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})` }}
            >
              <SvgProjection
                text={boardSvg}
                projectId={projectId}
                revision={bundle.revision}
                label="Board projection"
                layerSelectors={BOARD_LAYERS}
              />
              {viewBox ? (
                <BoardOverlay viewBox={viewBox} airwires={airwires} focusPoint={focusedPoint} />
              ) : null}
            </div>
          </div>
        ) : (
          <ErrorNotice message="No board projection available" />
        )}
        <LayerPalette />
      </div>
    </div>
  );
}
