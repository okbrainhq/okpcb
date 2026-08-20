// Manufacturing exports (phase8 §4.8). The browser never builds, edits,
// reparses, or repackages manufacturing files: it fetches the exact endpoint
// bytes as a Blob, honors the server `Content-Disposition` filename, and hands
// the blob to the object-URL download lifecycle. A `422 SEMANTIC_INVALID` from
// an export endpoint is surfaced as an `ApiError` carrying the fab diagnostics.

import { apiClient } from './client';
import { ApiError, classifyError } from './errors';
import { downloadBlob, filenameFromContentDisposition } from './downloads';
import type { ObjectUrlLifecycle } from './downloads';

export type ExportKind = 'bom' | 'cpl' | 'gerber';

type ExportPath =
  | '/projects/{id}/export/bom.csv'
  | '/projects/{id}/export/cpl.csv'
  | '/projects/{id}/export/gerber.zip';

const EXPORT_PATHS: Record<ExportKind, ExportPath> = {
  bom: '/projects/{id}/export/bom.csv',
  cpl: '/projects/{id}/export/cpl.csv',
  gerber: '/projects/{id}/export/gerber.zip',
};

const FALLBACK_EXTENSION: Record<ExportKind, string> = {
  bom: 'csv',
  cpl: 'csv',
  gerber: 'zip',
};

export interface ExportFile {
  readonly blob: Blob;
  readonly filename: string;
}

/**
 * Fetch the raw export bytes and the server-provided filename. Returns the
 * exact response bytes unmodified; throws `ApiError` on 404/422 so the caller
 * can render the fab diagnostics without ever parsing the CSV/ZIP.
 */
export async function fetchExportFile(projectId: string, kind: ExportKind): Promise<ExportFile> {
  const { data, error, response } = await apiClient.GET(EXPORT_PATHS[kind], {
    params: { path: { id: projectId } },
    parseAs: 'blob',
  });
  if (error || !data) {
    throw new ApiError(classifyError(response.status, error));
  }
  const disposition = response.headers.get('content-disposition');
  const filename =
    filenameFromContentDisposition(disposition) ?? `${kind}.${FALLBACK_EXTENSION[kind]}`;
  return { blob: data, filename };
}

/** Fetch and download an export file using the object-URL lifecycle. */
export async function downloadExport(
  projectId: string,
  kind: ExportKind,
  lifecycle?: ObjectUrlLifecycle,
): Promise<string> {
  const { blob, filename } = await fetchExportFile(projectId, kind);
  return downloadBlob(blob, filename, lifecycle);
}
