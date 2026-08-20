// Pointer-to-SVG selection resolution. Reads only kernel-provided `data-*`
// attributes for ephemeral hover/selection; never rewrites SVG geometry.

export interface SvgSelection {
  readonly partId: string | null;
  readonly netId: string | null;
  readonly ref: string | null;
}

const SELECTOR =
  '[data-part-id],[data-net-id],[data-trace-id],[data-via-id],[data-contour-id],[data-zone-id]';

export function resolveSvgSelection(target: EventTarget | null): SvgSelection {
  if (!(target instanceof Element)) {
    return { partId: null, netId: null, ref: null };
  }
  const el = target.closest(SELECTOR);
  if (!el) return { partId: null, netId: null, ref: null };

  const partId = el.getAttribute('data-part-id');
  const netId = el.getAttribute('data-net-id');
  const traceId = el.getAttribute('data-trace-id');
  const viaId = el.getAttribute('data-via-id');
  const contourId = el.getAttribute('data-contour-id');
  const zoneId = el.getAttribute('data-zone-id');

  return {
    partId,
    netId,
    ref: traceId ?? viaId ?? contourId ?? zoneId ?? partId ?? netId,
  };
}
