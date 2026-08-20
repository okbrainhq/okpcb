import { describe, expect, it } from 'vitest';
import { parseSvgRootAttributes, prepareKernelSvg } from './svg-contract';

function validSvg(projectId: string, revision: number): string {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="100" height="100" role="img" data-project-id="${projectId}" data-revision="${revision}">
  <g id="layer--F.Cu" data-layer="F.Cu"><circle id="pad" cx="1" cy="2" r="3" data-part-id="p1"/></g>
</svg>
`;
}

describe('prepareKernelSvg', () => {
  it('accepts a valid kernel SVG and preserves ids/data attributes', () => {
    const result = prepareKernelSvg(validSvg('proj_1', 2), 'proj_1', 2);
    expect(result.ok).toBe(true);
    if (result.ok) {
      expect(result.html).toContain('id="pad"');
      expect(result.html).toContain('data-part-id="p1"');
      expect(result.viewBox).toEqual({ x: 0, y: 0, w: 100, h: 100 });
    }
  });

  it('rejects a wrong project id', () => {
    expect(prepareKernelSvg(validSvg('proj_1', 2), 'proj_2', 2).ok).toBe(false);
  });

  it('rejects a wrong revision', () => {
    expect(prepareKernelSvg(validSvg('proj_1', 2), 'proj_1', 3).ok).toBe(false);
  });

  it('rejects an invalid viewBox', () => {
    const bad = validSvg('proj_1', 2).replace('viewBox="0 0 100 100"', 'viewBox="0 0 nope"');
    expect(prepareKernelSvg(bad, 'proj_1', 2).ok).toBe(false);
  });

  it('strips a script element', () => {
    const withScript = validSvg('proj_1', 2).replace('</svg>', '<script>alert(1)</script></svg>');
    const result = prepareKernelSvg(withScript, 'proj_1', 2);
    expect(result.ok).toBe(true);
    if (result.ok) expect(result.html).not.toContain('<script');
  });

  it('strips event-handler attributes', () => {
    const withHandler = validSvg('proj_1', 2).replace(
      'data-part-id="p1"',
      'data-part-id="p1" onclick="alert(1)"',
    );
    const result = prepareKernelSvg(withHandler, 'proj_1', 2);
    expect(result.ok).toBe(true);
    if (result.ok) expect(result.html).not.toContain('onclick');
  });

  it('strips a foreignObject', () => {
    const withForeign = validSvg('proj_1', 2).replace(
      '</svg>',
      '<foreignObject><div>x</div></foreignObject></svg>',
    );
    const result = prepareKernelSvg(withForeign, 'proj_1', 2);
    expect(result.ok).toBe(true);
    if (result.ok) expect(result.html).not.toContain('foreignObject');
  });

  it('strips an external url() in a style attribute', () => {
    const withUrl = validSvg('proj_1', 2).replace(
      'data-part-id="p1"',
      'data-part-id="p1" style="fill:url(http://evil/x)"',
    );
    const result = prepareKernelSvg(withUrl, 'proj_1', 2);
    expect(result.ok).toBe(true);
    if (result.ok) expect(result.html).not.toContain('url(');
  });

  it('rejects a parser error', () => {
    const malformed =
      '<svg xmlns="http://www.w3.org/2000/svg" data-project-id="proj_1" data-revision="2" viewBox="0 0 10 10"><unclosed>';
    expect(prepareKernelSvg(malformed, 'proj_1', 2).ok).toBe(false);
  });
});

describe('parseSvgRootAttributes', () => {
  it('extracts project id, revision, and viewBox', () => {
    expect(parseSvgRootAttributes(validSvg('proj_1', 2))).toEqual({
      projectId: 'proj_1',
      revision: 2,
      viewBox: '0 0 100 100',
    });
  });

  it('returns nulls when the root is missing', () => {
    expect(parseSvgRootAttributes('not svg at all')).toEqual({
      projectId: null,
      revision: null,
      viewBox: null,
    });
  });
});
