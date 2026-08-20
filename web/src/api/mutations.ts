// Typed mutation transport (phase8 §8). This is the only place the operation
// pipeline touches the network, and it does so exclusively through the typed
// `apiClient`. The frozen serialized envelope bytes are reused verbatim via a
// per-request `bodySerializer`, so validate/commit/retry all send byte-identical
// bodies for the same `op_id`.

import { apiClient } from './client';
import { ApiError, classifyError } from './errors';
import type { ErrorEnvelope } from './wire';
import type {
  CandidateCheckRequest,
  CandidateCheckResponse,
  OperationEnvelope,
  OperationResult,
} from './wire';
import type { OpsCallResult, OpsTransport } from '../operations/submit';
import type { LeaseTransport } from '../operations/lease-session';

interface OpenApiFetchResult<T> {
  data?: T;
  error?: ErrorEnvelope | undefined;
  response: Response;
}

function toOpsResult<T>(result: OpenApiFetchResult<T>): OpsCallResult<T> {
  return { status: result.response.status, data: result.data, error: result.error };
}

/** The real `OpsTransport` backed by the typed client. */
export const apiOpsTransport: OpsTransport = {
  async validate(projectId, envelope, bodyBytes) {
    const result = await apiClient.POST('/projects/{id}/ops/validate', {
      params: { path: { id: projectId } },
      body: envelope,
      bodySerializer: () => bodyBytes,
    });
    return toOpsResult(result);
  },

  async commit(projectId, envelope, bodyBytes) {
    const result = await apiClient.POST('/projects/{id}/ops', {
      params: { path: { id: projectId } },
      body: envelope,
      bodySerializer: () => bodyBytes,
    });
    return toOpsResult(result);
  },
};

/** The real `LeaseTransport` backed by the typed client. */
export const apiLeaseTransport: LeaseTransport = {
  async acquire(projectId, author) {
    const { data, error, response } = await apiClient.POST('/projects/{id}/lease', {
      params: { path: { id: projectId } },
      body: { author },
    });
    return { status: response.status, data, error };
  },

  async release(projectId, author) {
    const { error, response } = await apiClient.DELETE('/projects/{id}/lease', {
      params: { path: { id: projectId }, query: { author } },
    });
    return { status: response.status, error };
  },
};

/**
 * Dry-run proposed copper geometry against the kernel (`/copper/candidates/check`).
 * The request carries the exact draft objects; candidate checking never creates
 * copper. On a non-200 the server diagnostics are surfaced as an `ApiError`.
 */
export async function checkCandidates(
  projectId: string,
  request: CandidateCheckRequest,
): Promise<CandidateCheckResponse> {
  const { data, error, response } = await apiClient.POST('/projects/{id}/copper/candidates/check', {
    params: { path: { id: projectId } },
    body: request,
  });
  if (!data) {
    throw new ApiError(classifyError(response.status, error));
  }
  return data;
}

export type { OperationEnvelope, OperationResult };
