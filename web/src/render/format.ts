// Display-only formatting for integer micrometres and millidegrees. A formatted
// decimal string is never round-tripped back into authoritative state; the
// server remains the source of truth for all geometry.

/** Format an integer micrometre length as an exact "N µm" string. */
export function formatLengthUm(um: number): string {
  if (!Number.isSafeInteger(um)) return String(um);
  return `${um} µm`;
}

/** Display-only: convert integer micrometres to millimetres with 3 decimals. */
export function formatMm(um: number): string {
  if (!Number.isSafeInteger(um)) return String(um);
  const sign = um < 0 ? '-' : '';
  return `${sign}${(Math.abs(um) / 1000).toFixed(3)} mm`;
}

/** Format an integer millidegree angle as degrees. */
export function formatAngleMdeg(mdeg: number): string {
  if (!Number.isSafeInteger(mdeg)) return String(mdeg);
  const sign = mdeg < 0 ? '-' : '';
  const abs = Math.abs(mdeg);
  const deg = abs / 1000;
  const decimals = abs % 1000 === 0 ? 0 : 3;
  let num = deg.toFixed(decimals);
  if (decimals > 0) {
    num = num.replace(/0+$/, '').replace(/\.$/, '');
  }
  return `${sign}${num}°`;
}

/** Format a counted integer (e.g. airwire count) as a plain integer string. */
export function formatCount(n: number): string {
  if (!Number.isSafeInteger(n)) return String(n);
  return `${n}`;
}
