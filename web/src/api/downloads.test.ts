import { describe, expect, it } from 'vitest';
import { downloadBlob, filenameFromContentDisposition } from './downloads';

describe('filenameFromContentDisposition', () => {
  it('parses a quoted filename', () => {
    expect(filenameFromContentDisposition('attachment; filename="board-r2-gerber.zip"')).toBe(
      'board-r2-gerber.zip',
    );
  });

  it('parses an unquoted filename', () => {
    expect(filenameFromContentDisposition('attachment; filename=board.csv')).toBe('board.csv');
  });

  it('parses an RFC 5987 filename*', () => {
    expect(filenameFromContentDisposition("attachment; filename*=UTF-8''b%C3%B4ard.csv")).toBe(
      'bôard.csv',
    );
  });

  it('returns null when no filename is present', () => {
    expect(filenameFromContentDisposition(null)).toBeNull();
    expect(filenameFromContentDisposition('attachment')).toBeNull();
  });
});

describe('downloadBlob', () => {
  it('creates and revokes an object URL and downloads with the filename', () => {
    const created: string[] = [];
    const revoked: string[] = [];
    const lifecycle = {
      createObjectURL: () => {
        created.push('blob:fake');
        return 'blob:fake';
      },
      revokeObjectURL: (url: string) => {
        revoked.push(url);
      },
    };

    const url = downloadBlob(new Blob(['x']), 'a.zip', lifecycle);
    expect(url).toBe('blob:fake');
    expect(created).toEqual(['blob:fake']);
    expect(revoked).toEqual(['blob:fake']);
  });
});
