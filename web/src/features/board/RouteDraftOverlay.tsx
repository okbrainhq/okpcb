import { useRouteStore } from './route-store';
import type { ViewBox } from '../../render/coordinates';

interface RouteDraftOverlayProps {
  readonly viewBox: ViewBox;
}

/**
 * Non-authoritative draft overlay for the route/via tools. Draws the in-progress
 * polyline and via marker in board SVG coordinates (Y-down: world Y is negated).
 * This preview computes no geometry and proves nothing about clearance or
 * connectivity — it is visibly styled as a draft only.
 */
export function RouteDraftOverlay({ viewBox }: RouteDraftOverlayProps) {
  const tool = useRouteStore((state) => state.tool);
  const routeStart = useRouteStore((state) => state.routeStart);
  const routeVertices = useRouteStore((state) => state.routeVertices);
  const viaPosition = useRouteStore((state) => state.viaPosition);
  const viaDiameterUm = useRouteStore((state) => state.viaDiameterUm);

  if (tool === 'select') return null;

  const vb = `${viewBox.x} ${viewBox.y} ${viewBox.w} ${viewBox.h}`;
  const points: string[] = [];
  if (routeStart) {
    points.push(`${routeStart.x_um},${-routeStart.y_um}`);
    for (const v of routeVertices) {
      points.push(`${v.x_um},${-v.y_um}`);
    }
  }

  return (
    <svg
      className="route-draft-overlay"
      viewBox={vb}
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      {tool === 'route' && points.length > 0 ? (
        <g className="route-draft">
          <polyline points={points.join(' ')} className="route-draft__line" />
          {routeStart ? <circle cx={routeStart.x_um} cy={-routeStart.y_um} r={100} /> : null}
          {routeVertices.map((v, i) => (
            <circle key={i} cx={v.x_um} cy={-v.y_um} r={100} />
          ))}
        </g>
      ) : null}
      {tool === 'via' && viaPosition ? (
        <g className="route-draft">
          <circle
            cx={viaPosition.x_um}
            cy={-viaPosition.y_um}
            r={viaDiameterUm / 2}
            className="route-draft__via"
          />
        </g>
      ) : null}
    </svg>
  );
}
