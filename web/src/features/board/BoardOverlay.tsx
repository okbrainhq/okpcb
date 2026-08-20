import type { Airwire } from '../../api/wire';
import type { ViewBox } from '../../render/coordinates';
import type { FocusPoint } from '../../state/editor-store';

interface BoardOverlayProps {
  readonly viewBox: ViewBox;
  readonly airwires: readonly Airwire[];
  readonly focusPoint: FocusPoint | null;
}

/**
 * Non-authoritative overlay over the kernel board SVG (same viewBox). Draws
 * server ratsnest airwires and the focused diagnostic location. The board SVG
 * is Y-down, so world Y is negated. This computes no geometry itself.
 */
export function BoardOverlay({ viewBox, airwires, focusPoint }: BoardOverlayProps) {
  const vb = `${viewBox.x} ${viewBox.y} ${viewBox.w} ${viewBox.h}`;
  return (
    <svg
      className="board-overlay"
      viewBox={vb}
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      {airwires.map((airwire, index) => (
        <line
          key={`${airwire.net_id}:${index}`}
          x1={airwire.from.x_um}
          y1={-airwire.from.y_um}
          x2={airwire.to.x_um}
          y2={-airwire.to.y_um}
          data-net-id={airwire.net_id}
        />
      ))}
      {focusPoint ? (
        <g className="board-overlay__focus">
          <circle cx={focusPoint.xUm} cy={-focusPoint.yUm} r={600} />
          <line
            x1={focusPoint.xUm - 1200}
            y1={-focusPoint.yUm}
            x2={focusPoint.xUm + 1200}
            y2={-focusPoint.yUm}
          />
          <line
            x1={focusPoint.xUm}
            y1={-focusPoint.yUm - 1200}
            x2={focusPoint.xUm}
            y2={-focusPoint.yUm + 1200}
          />
        </g>
      ) : null}
    </svg>
  );
}
