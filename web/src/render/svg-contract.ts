// Kernel SVG verification + sanitization (phase8 §6.2).
//
// Kernel SVG is treated as untrusted input: before it reaches the projection
// host it is parsed with DOMParser, checked for the exact project/revision
// contract and a valid integer viewBox, stripped of forbidden nodes/attributes
// (scripts, foreignObject, event handlers, external URLs), and sanitized with an
// SVG allow-list that preserves kernel IDs and `data-*`/ARIA attributes.

import { parseViewBox } from './coordinates';
import type { ViewBox } from './coordinates';

export interface SvgRootAttributes {
  readonly projectId: string | null;
  readonly revision: number | null;
  readonly viewBox: string | null;
}

const ROOT_TAG_RE = /<svg\b[^>]*>/i;

/**
 * Lightweight (regex-only) extraction of the root `data-project-id`,
 * `data-revision`, and `viewBox` attributes. Used by the coherent-revision
 * barrier to read a projection's revision without a full DOM parse.
 */
export function parseSvgRootAttributes(text: string): SvgRootAttributes {
  const match = ROOT_TAG_RE.exec(text);
  if (!match) return { projectId: null, revision: null, viewBox: null };
  const tag = match[0];

  const extract = (name: string): string | null => {
    const key = `${name}=`;
    const idx = tag.indexOf(key);
    if (idx === -1) return null;
    const rest = tag.slice(idx + key.length);
    const quote = rest[0];
    if (quote === '"' || quote === "'") {
      const end = rest.indexOf(quote, 1);
      if (end === -1) return null;
      return rest.slice(1, end);
    }
    const end = rest.search(/[\s>]/);
    return end === -1 ? rest : rest.slice(0, end);
  };

  const revisionRaw = extract('data-revision');
  const revision = revisionRaw === null ? null : Number(revisionRaw);
  return {
    projectId: extract('data-project-id'),
    revision: revision !== null && Number.isSafeInteger(revision) ? revision : null,
    viewBox: extract('viewBox'),
  };
}

export type SvgPrepareResult =
  { ok: true; html: string; viewBox: ViewBox } | { ok: false; reason: string };

const ALLOWED_ELEMENTS = new Set([
  'svg',
  'g',
  'path',
  'circle',
  'rect',
  'line',
  'ellipse',
  'polygon',
  'polyline',
  'text',
  'tspan',
  'title',
  'desc',
  'style',
  'defs',
  'clippath',
  'mask',
  'lineargradient',
  'radialgradient',
  'stop',
]);

const ALLOWED_ATTRIBUTES = new Set([
  'id',
  'class',
  'role',
  'aria-labelledby',
  'aria-label',
  'aria-hidden',
  'xmlns',
  'viewbox',
  'width',
  'height',
  'preserveaspectratio',
  'd',
  'x',
  'y',
  'x1',
  'y1',
  'x2',
  'y2',
  'cx',
  'cy',
  'r',
  'rx',
  'ry',
  'points',
  'transform',
  'fill',
  'fill-opacity',
  'fill-rule',
  'stroke',
  'stroke-width',
  'stroke-linecap',
  'stroke-linejoin',
  'stroke-dasharray',
  'stroke-opacity',
  'opacity',
  'text-anchor',
  'dominant-baseline',
  'font-family',
  'font-size',
  'font-weight',
  'textlength',
  'lengthadjust',
  'display',
  'visibility',
  'clip-path',
  'mask',
  'style',
  'vector-effect',
]);

function isEventHandlerName(name: string): boolean {
  return /^on/i.test(name);
}

function isUnsafeCss(css: string): boolean {
  const lower = css.toLowerCase();
  return (
    lower.includes('url(') ||
    lower.includes('@import') ||
    lower.includes('javascript:') ||
    lower.includes('expression(') ||
    lower.includes('data:')
  );
}

/** Mutate an element in place: strip forbidden nodes/attributes. */
function sanitizeElement(root: Element): string | null {
  const all = [root, ...Array.from(root.querySelectorAll('*'))];
  for (const el of all) {
    // A descendant of an already-removed forbidden subtree is disconnected.
    if (!el.isConnected) continue;

    const tag = el.tagName.toLowerCase();
    if (!ALLOWED_ELEMENTS.has(tag)) {
      el.parentNode?.removeChild(el);
      continue;
    }

    for (const attr of Array.from(el.attributes)) {
      const name = attr.name.toLowerCase();
      const allowed =
        ALLOWED_ATTRIBUTES.has(name) || name.startsWith('data-') || name.startsWith('aria-');
      if (!allowed || isEventHandlerName(name)) {
        el.removeAttribute(attr.name);
      }
    }

    const styleAttr = el.getAttribute('style');
    if (styleAttr !== null && isUnsafeCss(styleAttr)) {
      el.removeAttribute('style');
    }

    if (tag === 'style') {
      const css = el.textContent ?? '';
      if (isUnsafeCss(css)) {
        return 'unsafe CSS in <style> element';
      }
    }
  }
  return null;
}

/**
 * Parse, verify, and sanitize kernel SVG text. On success returns the
 * sanitized markup ready to mount plus its parsed viewBox.
 */
export function prepareKernelSvg(
  text: string,
  expectedProjectId: string,
  expectedRevision: number,
): SvgPrepareResult {
  const doc = new DOMParser().parseFromString(text, 'image/svg+xml');
  if (doc.getElementsByTagName('parsererror').length > 0) {
    return { ok: false, reason: 'SVG parse error' };
  }

  const root = doc.documentElement;
  if (root.tagName.toLowerCase() !== 'svg') {
    return { ok: false, reason: 'root is not <svg>' };
  }
  if (root.namespaceURI !== 'http://www.w3.org/2000/svg') {
    return { ok: false, reason: 'root is not in the SVG namespace' };
  }

  const projectId = root.getAttribute('data-project-id');
  const revisionRaw = root.getAttribute('data-revision');
  const revision = revisionRaw === null ? null : Number(revisionRaw);
  if (projectId !== expectedProjectId) {
    return { ok: false, reason: `data-project-id ${projectId ?? 'null'} != ${expectedProjectId}` };
  }
  if (revision !== expectedRevision || revision === null || !Number.isSafeInteger(revision)) {
    return { ok: false, reason: `data-revision ${revisionRaw ?? 'null'} != ${expectedRevision}` };
  }

  const viewBox = parseViewBox(root.getAttribute('viewBox'));
  if (!viewBox) {
    return { ok: false, reason: 'invalid viewBox' };
  }
  if (viewBox.w <= 0 || viewBox.h <= 0) {
    return { ok: false, reason: 'non-positive viewBox' };
  }

  const sanitizeError = sanitizeElement(root);
  if (sanitizeError) {
    return { ok: false, reason: sanitizeError };
  }

  return {
    ok: true,
    html: new XMLSerializer().serializeToString(root),
    viewBox,
  };
}
