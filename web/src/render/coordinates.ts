// Presentation-only coordinate transforms. This module performs no footprint,
// pad, copper, collision, clearance, connectivity, or rules computation; those
// facts come exclusively from the kernel endpoints.

export interface ViewBox {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

/**
 * Parse an SVG `viewBox="min-x min-y width height"` into four integers. Returns
 * `null` when the value is absent or any component is not a safe integer.
 */
export function parseViewBox(value: string | null | undefined): ViewBox | null {
  if (!value) return null;
  const parts = value
    .trim()
    .split(/[\s,]+/)
    .filter((p) => p.length > 0);
  if (parts.length !== 4) return null;
  const nums = parts.map((p) => Number(p));
  const [x, y, w, h] = nums;
  if (
    x === undefined ||
    y === undefined ||
    w === undefined ||
    h === undefined ||
    !Number.isSafeInteger(x) ||
    !Number.isSafeInteger(y) ||
    !Number.isSafeInteger(w) ||
    !Number.isSafeInteger(h)
  ) {
    return null;
  }
  return { x, y, w, h };
}

/**
 * The board SVG uses a Y-down coordinate space (positive Y grows downward),
 * while board world coordinates are Y-up. Convert a board SVG Y to world Y.
 */
export function svgYToWorldY(svgY: number): number {
  return -svgY;
}

/** Convert a board world Y to the SVG Y-down coordinate. */
export function worldYToSvgY(worldY: number): number {
  return -worldY;
}

/**
 * Convert a viewport (CSS pixel) point to SVG user coordinates given a client
 * rectangle for the rendered `<svg>` and its `viewBox`. Uses only the
 * presentation transform; returns floats, never authoritative geometry.
 */
export function viewportToSvg(
  clientX: number,
  clientY: number,
  rect: {
    readonly left: number;
    readonly top: number;
    readonly width: number;
    readonly height: number;
  },
  viewBox: ViewBox,
): { x: number; y: number } {
  const x = viewBox.x + ((clientX - rect.left) / rect.width) * viewBox.w;
  const y = viewBox.y + ((clientY - rect.top) / rect.height) * viewBox.h;
  return { x, y };
}
