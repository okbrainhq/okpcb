// Typed media handling for non-JSON v1 responses. JSON is the client default
// (parsed by openapi-fetch); SVG is read as text, and CSV/ZIP are read as
// Blobs so their bytes are preserved for download.

export type MediaKind = 'svg' | 'csv' | 'zip';

export const MEDIA_PARSE_AS = {
  svg: 'text',
  csv: 'blob',
  zip: 'blob',
} as const;

export type MediaParseAs = (typeof MEDIA_PARSE_AS)[MediaKind];

export function parseAsForKind(kind: MediaKind): MediaParseAs {
  return MEDIA_PARSE_AS[kind];
}

function normalizedMediaType(contentType: string | null | undefined): string {
  if (!contentType) return '';
  return contentType.split(';', 1)[0]?.trim().toLowerCase() ?? '';
}

export function isSvgMediaType(contentType: string | null | undefined): boolean {
  return normalizedMediaType(contentType) === 'image/svg+xml';
}

export function isZipMediaType(contentType: string | null | undefined): boolean {
  return normalizedMediaType(contentType) === 'application/zip';
}

export function isCsvMediaType(contentType: string | null | undefined): boolean {
  return normalizedMediaType(contentType) === 'text/csv';
}

/**
 * A protocol error raised when a response's declared media type does not match
 * what the generated OpenAPI contract promises. This is shown separately from a
 * domain rejection (ErrorEnvelope).
 */
export class MediaTypeError extends Error {
  constructor(
    readonly expected: string,
    readonly actual: string | null,
  ) {
    super(`unexpected media type: expected ${expected}, got ${actual ?? 'none'}`);
    this.name = 'MediaTypeError';
  }
}
