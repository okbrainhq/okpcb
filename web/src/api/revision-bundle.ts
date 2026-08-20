// Coherent-revision barrier (phase8 §6.1).
//
// Endpoints are not revision-pinned URLs, so publishing independently fetched
// projections could produce a mixed-revision screen during concurrent writes.
// `loadRevisionBundle` implements the double-read barrier: fetch the head
// revision N (+ ETag), fetch all required projections/SVG concurrently, require
// every JSON `revision` and every SVG `data-revision` to equal N, then re-read
// the head and require it still equals N before publishing. A bounded retry
// discards incoherent attempts; after repeated churn the last coherent bundle
// is surfaced with a stale flag.

import { apiClient } from './client';
import { ApiError, classifyError } from './errors';
import { parseSvgRootAttributes } from '../render/svg-contract';
import type { ErrorEnvelope } from './wire';
import type {
  BoardResponse,
  ChecksEnvelope,
  CopperResponse,
  NetsResponse,
  PartsResponse,
  ProjectSnapshot,
  RatsnestResponse,
} from './wire';

export type ResourceKey =
  'board' | 'parts' | 'nets' | 'copper' | 'ratsnest' | 'checks' | 'wiringSvg' | 'boardSvg';

export interface JsonResource<T> {
  readonly projectId: string;
  readonly revision: number;
  readonly data: T;
}

export interface SvgResource {
  readonly projectId: string;
  readonly revision: number;
  readonly text: string;
}

export interface FetchedResources {
  board?: JsonResource<BoardResponse>;
  parts?: JsonResource<PartsResponse>;
  nets?: JsonResource<NetsResponse>;
  copper?: JsonResource<CopperResponse>;
  ratsnest?: JsonResource<RatsnestResponse>;
  checks?: JsonResource<ChecksEnvelope>;
  wiringSvg?: SvgResource;
  boardSvg?: SvgResource;
}

export interface FetchedBundle {
  readonly snapshot: ProjectSnapshot;
  readonly etag: string | null;
  readonly headRevision: number;
  readonly headRevisionAfter: number | null;
  readonly resources: FetchedResources;
}

/** A coherent bundle, with each projection unwrapped from its identity check. */
export interface RevisionBundle {
  readonly projectId: string;
  readonly revision: number;
  readonly etag: string | null;
  readonly snapshot: ProjectSnapshot;
  readonly board: BoardResponse | null;
  readonly parts: PartsResponse | null;
  readonly nets: NetsResponse | null;
  readonly copper: CopperResponse | null;
  readonly ratsnest: RatsnestResponse | null;
  readonly checks: ChecksEnvelope | null;
  readonly wiringSvg: string | null;
  readonly boardSvg: string | null;
}

export type Coherence = { coherent: true } | { coherent: false; reason: string };

export type LoadRevisionBundleResult =
  | { status: 'ok'; bundle: RevisionBundle }
  | { status: 'stale'; bundle: RevisionBundle | null; reason: string };

/** A `{projectId, revision}` identity common to JSON and SVG resources. */
interface ResourceIdentity {
  readonly projectId: string;
  readonly revision: number;
}

/**
 * Pure coherence check: the head snapshot, the re-read head, and every fetched
 * projection/SVG must all agree on the project id and revision N.
 */
export function evaluateCoherence(projectId: string, fetched: FetchedBundle): Coherence {
  const n = fetched.headRevision;
  if (fetched.snapshot.id !== projectId) {
    return { coherent: false, reason: 'snapshot project id mismatch' };
  }
  if (fetched.snapshot.revision !== n) {
    return { coherent: false, reason: 'snapshot revision mismatch' };
  }
  if (fetched.headRevisionAfter !== n) {
    return { coherent: false, reason: 'head changed during read' };
  }

  const resources: ReadonlyArray<readonly [string, ResourceIdentity | undefined]> = [
    ['board', fetched.resources.board],
    ['parts', fetched.resources.parts],
    ['nets', fetched.resources.nets],
    ['copper', fetched.resources.copper],
    ['ratsnest', fetched.resources.ratsnest],
    ['checks', fetched.resources.checks],
    ['wiringSvg', fetched.resources.wiringSvg],
    ['boardSvg', fetched.resources.boardSvg],
  ];
  for (const [label, identity] of resources) {
    if (!identity) continue;
    if (identity.projectId !== projectId) {
      return { coherent: false, reason: `${label} project id mismatch` };
    }
    if (identity.revision !== n) {
      return { coherent: false, reason: `${label} revision ${identity.revision} != ${n}` };
    }
  }
  return { coherent: true };
}

function toBundle(projectId: string, fetched: FetchedBundle): RevisionBundle {
  return {
    projectId,
    revision: fetched.headRevision,
    etag: fetched.etag,
    snapshot: fetched.snapshot,
    board: fetched.resources.board?.data ?? null,
    parts: fetched.resources.parts?.data ?? null,
    nets: fetched.resources.nets?.data ?? null,
    copper: fetched.resources.copper?.data ?? null,
    ratsnest: fetched.resources.ratsnest?.data ?? null,
    checks: fetched.resources.checks?.data ?? null,
    wiringSvg: fetched.resources.wiringSvg?.text ?? null,
    boardSvg: fetched.resources.boardSvg?.text ?? null,
  };
}

export interface LoadRevisionBundleOptions {
  readonly projectId: string;
  readonly resources: readonly ResourceKey[];
  readonly maxAttempts?: number;
  readonly fetchBundle?: FetchBundle;
}

export type FetchBundle = (
  projectId: string,
  resources: readonly ResourceKey[],
) => Promise<FetchedBundle>;

const DEFAULT_MAX_ATTEMPTS = 3;

export async function loadRevisionBundle(
  options: LoadRevisionBundleOptions,
): Promise<LoadRevisionBundleResult> {
  const { projectId, resources } = options;
  const maxAttempts = options.maxAttempts ?? DEFAULT_MAX_ATTEMPTS;
  const fetchBundle = options.fetchBundle ?? fetchRevisionBundle;

  let lastFetched: FetchedBundle | null = null;
  let lastReason = '';

  for (let attempt = 0; attempt < maxAttempts; attempt += 1) {
    const fetched = await fetchBundle(projectId, resources);
    const coherence = evaluateCoherence(projectId, fetched);
    if (coherence.coherent) {
      return { status: 'ok', bundle: toBundle(projectId, fetched) };
    }
    lastFetched = fetched;
    lastReason = coherence.reason;
  }

  return {
    status: 'stale',
    bundle: lastFetched ? toBundle(projectId, lastFetched) : null,
    reason: lastReason,
  };
}

// --- Real transport --------------------------------------------------------

interface FetchResult<T> {
  data?: T;
  error?: ErrorEnvelope | undefined;
  response: Response;
}

function asJsonResource<D extends { project_id: string; revision: number }>(
  result: FetchResult<D>,
): JsonResource<D> {
  if (!result.data) {
    throw new ApiError(classifyError(result.response.status, result.error));
  }
  return {
    projectId: result.data.project_id,
    revision: result.data.revision,
    data: result.data,
  };
}

async function fetchHead(
  projectId: string,
): Promise<{ snapshot: ProjectSnapshot; etag: string | null }> {
  const result = await apiClient.GET('/projects/{id}', {
    params: { path: { id: projectId } },
    cache: 'no-store',
  });
  if (!result.data) {
    throw new ApiError(classifyError(result.response.status, result.error));
  }
  return { snapshot: result.data, etag: result.response.headers.get('etag') };
}

async function fetchSvg(projectId: string, kind: 'wiringSvg' | 'boardSvg'): Promise<SvgResource> {
  const path =
    kind === 'wiringSvg' ? '/projects/{id}/render/wiring.svg' : '/projects/{id}/render/board.svg';
  const result = await apiClient.GET(path, {
    params: { path: { id: projectId } },
    cache: 'no-store',
    parseAs: 'text',
  });
  if (!result.data) {
    throw new ApiError(classifyError(result.response.status, result.error));
  }
  const attrs = parseSvgRootAttributes(result.data);
  if (attrs.projectId === null || attrs.revision === null) {
    throw new Error('SVG projection is missing data-project-id/data-revision');
  }
  return { projectId: attrs.projectId, revision: attrs.revision, text: result.data };
}

export const fetchRevisionBundle: FetchBundle = async (projectId, resources) => {
  const head = await fetchHead(projectId);
  const headRevision = head.snapshot.revision;

  const wanted = new Set(resources);
  const fetched: FetchedResources = {};
  await Promise.all(
    [...wanted].map(async (key) => {
      switch (key) {
        case 'board':
          fetched.board = asJsonResource(
            await apiClient.GET('/projects/{id}/board', {
              params: { path: { id: projectId } },
              cache: 'no-store',
            }),
          );
          break;
        case 'parts':
          fetched.parts = asJsonResource(
            await apiClient.GET('/projects/{id}/parts', {
              params: { path: { id: projectId } },
              cache: 'no-store',
            }),
          );
          break;
        case 'nets':
          fetched.nets = asJsonResource(
            await apiClient.GET('/projects/{id}/nets', {
              params: { path: { id: projectId } },
              cache: 'no-store',
            }),
          );
          break;
        case 'copper':
          fetched.copper = asJsonResource(
            await apiClient.GET('/projects/{id}/copper', {
              params: { path: { id: projectId } },
              cache: 'no-store',
            }),
          );
          break;
        case 'ratsnest':
          fetched.ratsnest = asJsonResource(
            await apiClient.GET('/projects/{id}/ratsnest', {
              params: { path: { id: projectId } },
              cache: 'no-store',
            }),
          );
          break;
        case 'checks':
          fetched.checks = asJsonResource(
            await apiClient.GET('/projects/{id}/checks', {
              params: { path: { id: projectId } },
              cache: 'no-store',
            }),
          );
          break;
        case 'wiringSvg':
          fetched.wiringSvg = await fetchSvg(projectId, 'wiringSvg');
          break;
        case 'boardSvg':
          fetched.boardSvg = await fetchSvg(projectId, 'boardSvg');
          break;
      }
    }),
  );

  const headAfter = await fetchHead(projectId);

  return {
    snapshot: head.snapshot,
    etag: head.etag,
    headRevision,
    headRevisionAfter: headAfter.snapshot.revision,
    resources: fetched,
  };
};
