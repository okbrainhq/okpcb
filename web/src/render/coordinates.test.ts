import { describe, expect, it } from 'vitest';
import { parseViewBox, svgYToWorldY, viewportToSvg, worldYToSvgY } from './coordinates';

describe('parseViewBox', () => {
  it('parses four integers', () => {
    expect(parseViewBox('0 0 1000 1000')).toEqual({ x: 0, y: 0, w: 1000, h: 1000 });
  });

  it('parses negative board coordinates', () => {
    expect(parseViewBox('-1000 -11000 12000 12000')).toEqual({
      x: -1000,
      y: -11000,
      w: 12000,
      h: 12000,
    });
  });

  it('rejects wrong arity or non-integers', () => {
    expect(parseViewBox('0 0 1000')).toBeNull();
    expect(parseViewBox('0 0 1000.5 1000')).toBeNull();
    expect(parseViewBox('0 0 a b')).toBeNull();
    expect(parseViewBox(null)).toBeNull();
  });
});

describe('Y inversion', () => {
  it('negates y (board SVG is Y-down, world is Y-up)', () => {
    expect(svgYToWorldY(500)).toBe(-500);
    expect(worldYToSvgY(-2000)).toBe(2000);
  });
});

describe('viewportToSvg', () => {
  it('maps a client point into the viewBox', () => {
    const viewBox = { x: 0, y: 0, w: 1000, h: 1000 };
    const rect = { left: 0, top: 0, width: 500, height: 500 };
    expect(viewportToSvg(250, 250, rect, viewBox)).toEqual({ x: 500, y: 500 });
  });

  it('offsets by the viewBox origin', () => {
    const viewBox = { x: -1000, y: -11000, w: 12000, h: 12000 };
    const rect = { left: 0, top: 0, width: 1200, height: 1200 };
    const result = viewportToSvg(600, 600, rect, viewBox);
    expect(result.x).toBeCloseTo(5000);
    expect(result.y).toBeCloseTo(-5000);
  });
});
