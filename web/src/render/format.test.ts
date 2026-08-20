import { describe, expect, it } from 'vitest';
import { formatAngleMdeg, formatCount, formatLengthUm, formatMm } from './format';

describe('formatMm', () => {
  it('formats integer micrometres as millimetres with 3 decimals', () => {
    expect(formatMm(1000)).toBe('1.000 mm');
    expect(formatMm(1234)).toBe('1.234 mm');
  });

  it('handles negative values', () => {
    expect(formatMm(-2500)).toBe('-2.500 mm');
  });
});

describe('formatLengthUm', () => {
  it('renders integer micrometres exactly', () => {
    expect(formatLengthUm(1234)).toBe('1234 µm');
  });

  it('does not fabricate decimals', () => {
    expect(formatLengthUm(1000)).toBe('1000 µm');
  });
});

describe('formatAngleMdeg', () => {
  it('renders whole degrees', () => {
    expect(formatAngleMdeg(90000)).toBe('90°');
  });

  it('renders fractional degrees with up to 3 decimals', () => {
    expect(formatAngleMdeg(90500)).toBe('90.5°');
    expect(formatAngleMdeg(90123)).toBe('90.123°');
  });

  it('handles negative millidegrees', () => {
    expect(formatAngleMdeg(-45000)).toBe('-45°');
  });
});

describe('formatCount', () => {
  it('renders integers', () => {
    expect(formatCount(7)).toBe('7');
  });
});
