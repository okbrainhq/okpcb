// Content-Disposition filename parsing and object-URL download lifecycle.
// The browser never builds, edits, reparses, or repackages manufacturing files;
// it only preserves the exact bytes and the server-provided filename.

/**
 * Parse the `filename` (or RFC 5987 `filename*`) parameter out of a
 * `Content-Disposition` header. Returns `null` when no usable name is present.
 */
export function filenameFromContentDisposition(header: string | null | undefined): string | null {
  if (!header) return null;

  let fallback: string | null = null;
  for (const rawPart of header.split(';')) {
    const part = rawPart.trim();
    const eq = part.indexOf('=');
    if (eq === -1) continue;
    const name = part.slice(0, eq).trim().toLowerCase();
    let value = part.slice(eq + 1).trim();

    if (name === 'filename*') {
      const match = /^UTF-8''(.+)$/i.exec(value);
      if (match) {
        try {
          return decodeURIComponent(match[1] ?? '');
        } catch {
          // fall through to the plain filename, if any
        }
      }
    } else if (name === 'filename') {
      if (value.startsWith('"') && value.endsWith('"') && value.length >= 2) {
        value = value.slice(1, -1);
      }
      fallback = value;
    }
  }
  return fallback;
}

export interface ObjectUrlLifecycle {
  createObjectURL(blob: Blob): string;
  revokeObjectURL(url: string): void;
}

const browserLifecycle: ObjectUrlLifecycle = {
  createObjectURL: (blob) => URL.createObjectURL(blob),
  revokeObjectURL: (url) => URL.revokeObjectURL(url),
};

/**
 * Download an already-fetched Blob using a temporary object URL and revoke it
 * after the download gesture. Returns the object URL that was created (for
 * tests to assert lifecycle calls).
 */
export function downloadBlob(
  blob: Blob,
  filename: string,
  lifecycle: ObjectUrlLifecycle = browserLifecycle,
): string {
  const url = lifecycle.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = filename;
  anchor.style.display = 'none';
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  lifecycle.revokeObjectURL(url);
  return url;
}
