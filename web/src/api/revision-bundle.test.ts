import { describe, expect, it, vi } from 'vitest';
import { evaluateCoherence, loadRevisionBundle } from './revision-bundle';
import type { FetchedBundle, FetchBundle } from './revision-bundle';
import { makeChecksEnvelope, makePartsResponse, makeSnapshot } from '../test/fixtures';

function coherentBundle(projectId: string, revision: number): FetchedBundle {
  const snapshot = makeSnapshot(projectId, revision, 'Demo');
  return {
    snapshot,
    etag: `"rev-${revision}"`,
    headRevision: revision,
    headRevisionAfter: revision,
    resources: {
      parts: { projectId, revision, data: makePartsResponse(projectId, revision, []) },
      checks: { projectId, revision, data: makeChecksEnvelope(projectId, revision) },
    },
  };
}

describe('evaluateCoherence', () => {
  it('accepts a fully coherent bundle', () => {
    expect(evaluateCoherence('proj_1', coherentBundle('proj_1', 2))).toEqual({ coherent: true });
  });

  it('rejects a resource revision mismatch', () => {
    const bundle = coherentBundle('proj_1', 2);
    const mismatch: FetchedBundle = {
      ...bundle,
      resources: {
        parts: { projectId: 'proj_1', revision: 1, data: makePartsResponse('proj_1', 1, []) },
      },
    };
    expect(evaluateCoherence('proj_1', mismatch).coherent).toBe(false);
  });

  it('rejects a resource project id mismatch', () => {
    const bundle = coherentBundle('proj_1', 2);
    const mismatch: FetchedBundle = {
      ...bundle,
      resources: {
        parts: { projectId: 'proj_2', revision: 2, data: makePartsResponse('proj_2', 2, []) },
      },
    };
    expect(evaluateCoherence('proj_1', mismatch).coherent).toBe(false);
  });

  it('rejects a head that changed during read', () => {
    const changed: FetchedBundle = { ...coherentBundle('proj_1', 2), headRevisionAfter: 3 };
    expect(evaluateCoherence('proj_1', changed).coherent).toBe(false);
  });

  it('rejects a snapshot project id mismatch', () => {
    expect(evaluateCoherence('proj_2', coherentBundle('proj_1', 2)).coherent).toBe(false);
  });
});

describe('loadRevisionBundle', () => {
  it('publishes a coherent bundle', async () => {
    const result = await loadRevisionBundle({
      projectId: 'proj_1',
      resources: ['parts', 'checks'],
      fetchBundle: () => Promise.resolve(coherentBundle('proj_1', 2)),
    });
    expect(result.status).toBe('ok');
    if (result.status === 'ok') {
      expect(result.bundle.revision).toBe(2);
      expect(result.bundle.parts?.revision).toBe(2);
      expect(result.bundle.checks?.revision).toBe(2);
    }
  });

  it('retries a mismatched first attempt and publishes the coherent second', async () => {
    const coherent = coherentBundle('proj_1', 2);
    const incoherent: FetchedBundle = {
      ...coherent,
      resources: {
        parts: { projectId: 'proj_1', revision: 1, data: makePartsResponse('proj_1', 1, []) },
      },
    };
    const fetchBundle = vi
      .fn<FetchBundle>()
      .mockResolvedValueOnce(incoherent)
      .mockResolvedValueOnce(coherent);

    const result = await loadRevisionBundle({
      projectId: 'proj_1',
      resources: ['parts'],
      fetchBundle,
    });
    expect(result.status).toBe('ok');
    expect(fetchBundle).toHaveBeenCalledTimes(2);
  });

  it('returns stale with the last bundle after bounded churn', async () => {
    const changed: FetchedBundle = { ...coherentBundle('proj_1', 2), headRevisionAfter: 3 };
    const fetchBundle = vi.fn<FetchBundle>().mockResolvedValue(changed);

    const result = await loadRevisionBundle({
      projectId: 'proj_1',
      resources: ['parts'],
      fetchBundle,
      maxAttempts: 3,
    });
    expect(result.status).toBe('stale');
    if (result.status === 'stale') {
      expect(result.reason).toContain('head changed');
      expect(result.bundle).not.toBeNull();
    }
    expect(fetchBundle).toHaveBeenCalledTimes(3);
  });
});
