import { useRouteStore } from './route-store';
import type { CopperLayer } from './route-draft';
import type { PointUm } from '../../api/wire';
import type { ViewBox } from '../../render/coordinates';

interface RouteDraftOverlayProps {
  readonly viewBox: ViewBox;
}

/** Per-layer CSS modifier so F.Cu and B.Cu draft segments are visually distinct. */
function layerClass(layer: CopperLayer): string {
  return layer === 'F.Cu' ? 'route-draft__line--f' : 'route-draft__line--b';
}

/** Serialize a start + vertices into an SVG polyline `points` string (Y negated). */
function pointsString(start: PointUm, vertices: readonly PointUm[]): string {
  const pts = [`${start.x_um},${-start.y_um}`];
  for (const v of vertices) pts.push(`${v.x_um},${-v.y_um}`);
  return pts.join(' ');
}

/**
 * Non-authoritative draft overlay for the route/via tools. Draws every
 * completed trace segment and via in the multi-via draft, plus the current
 * in-progress polyline, in board SVG coordinates (Y-down: world Y is negated).
 * This preview computes no geometry and proves nothing about clearance or
 * connectivity — it is visibly styled as a draft only.
 */
export function RouteDraftOverlay({ viewBox }: RouteDraftOverlayProps) {
  const tool = useRouteStore((state) => state.tool);
  const routeItems = useRouteStore((state) => state.routeItems);
  const routeStart = useRouteStore((state) => state.routeStart);
  const routeVertices = useRouteStore((state) => state.routeVertices);
  const routeLayer = useRouteStore((state) => state.routeLayer);
  const viaPosition = useRouteStore((state) => state.viaPosition);
  const viaDiameterUm = useRouteStore((state) => state.viaDiameterUm);

  if (tool === 'select') return null;

  const vb = `${viewBox.x} ${viewBox.y} ${viewBox.w} ${viewBox.h}`;

  const traceItems = routeItems.filter((item) => item.kind === 'trace');
  const viaItems = routeItems.filter((item) => item.kind === 'via');
  const currentPoints = routeStart ? pointsString(routeStart, routeVertices) : null;

  return (
    <svg
      className="route-draft-overlay"
      viewBox={vb}
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      {tool === 'route' ? (
        <g className="route-draft">
          {traceItems.map((t) => (
            <polyline
              key={t.id}
              points={pointsString(t.start, t.vertices)}
              className={`route-draft__line ${layerClass(t.layer)}`}
            />
          ))}
          {viaItems.map((v) => (
            <circle
              key={v.id}
              cx={v.position.x_um}
              cy={-v.position.y_um}
              r={v.diameterUm / 2}
              className="route-draft__via"
            />
          ))}
          {currentPoints ? (
            <>
              <polyline
                points={currentPoints}
                className={`route-draft__line ${layerClass(routeLayer)}`}
              />
              {routeStart ? <circle cx={routeStart.x_um} cy={-routeStart.y_um} r={100} /> : null}
              {routeVertices.map((v, i) => (
                <circle key={i} cx={v.x_um} cy={-v.y_um} r={100} />
              ))}
            </>
          ) : null}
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
