import { http, HttpResponse } from 'msw';
import { afterEach, describe, expect, it } from 'vitest';
import { ApiError } from './errors';
import { downloadExport, fetchExportFile } from './exports';
import { server } from '../test/server';

afterEach(() => {
  server.resetHandlers();
});

describe('fetchExportFile', () => {
  it('hits the exact BOM endpoint and preserves bytes + filename', async () => {
    server.use(
      http.get(
        '/api/v1/projects/:id/export/bom.csv',
        () =>
          new HttpResponse('ref,value\nR1,10k\n', {
            headers: {
              'Content-Type': 'text/csv',
              'Content-Disposition': 'attachment; filename="board-r2-bom.csv"',
            },
          }),
      ),
    );
    const file = await fetchExportFile('proj_1', 'bom');
    expect(file.filename).toBe('board-r2-bom.csv');
    expect(await file.blob.text()).toBe('ref,value\nR1,10k\n');
  });

  it('hits the Gerber endpoint and derives a zip filename', async () => {
    server.use(
      http.get(
        '/api/v1/projects/:id/export/gerber.zip',
        () =>
          new HttpResponse('PK\u0003\u0004', {
            headers: {
              'Content-Type': 'application/zip',
              'Content-Disposition': 'attachment; filename="board-r2-gerber.zip"',
            },
          }),
      ),
    );
    const file = await fetchExportFile('proj_1', 'gerber');
    expect(file.filename).toBe('board-r2-gerber.zip');
    expect(await file.blob.text()).toBe('PK\u0003\u0004');
  });

  it('throws ApiError with fab diagnostics on 422', async () => {
    server.use(
      http.get('/api/v1/projects/:id/export/bom.csv', () =>
        HttpResponse.json(
          {
            error: {
              code: 'SEMANTIC_INVALID',
              message: 'not manufacturable',
              path: null,
              current_revision: null,
              diagnostics: [
                {
                  id: 'd1',
                  code: 'FAB_MISSING_LCSC',
                  objects: [],
                  location: null,
                  measurements: [],
                  message: 'missing LCSC part numbers',
                },
              ],
            },
          },
          { status: 422 },
        ),
      ),
    );
    const error = await fetchExportFile('proj_1', 'bom').catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiError);
    if (error instanceof ApiError) {
      expect(error.problem.kind).toBe('semantic_invalid');
      expect(error.problem.diagnostics.map((d) => d.code)).toContain('FAB_MISSING_LCSC');
    }
  });
});

describe('downloadExport', () => {
  it('downloads the fetched blob with the server filename', async () => {
    server.use(
      http.get(
        '/api/v1/projects/:id/export/cpl.csv',
        () =>
          new HttpResponse('ref,x,y\n', {
            headers: {
              'Content-Type': 'text/csv',
              'Content-Disposition': 'attachment; filename="board-r2-cpl.csv"',
            },
          }),
      ),
    );
    const created: string[] = [];
    const url = await downloadExport('proj_1', 'cpl', {
      createObjectURL: () => {
        created.push('blob:x');
        return 'blob:x';
      },
      revokeObjectURL: () => {},
    });
    expect(url).toBe('blob:x');
    expect(created).toEqual(['blob:x']);
  });
});
