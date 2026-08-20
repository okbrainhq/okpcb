// TanStack Query hooks — the only place application code issues v1 requests.
// All reads go through the typed `apiClient`; mutable projections and SVGs use
// `cache: 'no-store'`; the coherent-revision barrier owns the read path for
// anything shown together on screen.

import { useMutation, useQuery } from '@tanstack/react-query';
import { apiClient } from './client';
import { ApiError, classifyError } from './errors';
import { loadRevisionBundle } from './revision-bundle';
import type { LoadRevisionBundleResult, ResourceKey } from './revision-bundle';
import type { ConnectivityResponse, LeaseState, PartType, ProjectSnapshot } from './wire';

export const queryKeys = {
  project: (id: string) => ['project', id] as const,
  lease: (id: string) => ['lease', id] as const,
  revisionBundle: (id: string, resources: readonly ResourceKey[]) =>
    ['revision-bundle', id, [...resources].sort()] as const,
  connectivity: (id: string, netId: string) => ['connectivity', id, netId] as const,
  partType: (partTypeId: string, version: number) => ['part-type', partTypeId, version] as const,
};

export function useProjectQuery(projectId: string) {
  return useQuery({
    queryKey: queryKeys.project(projectId),
    queryFn: async (): Promise<ProjectSnapshot> => {
      const { data, error, response } = await apiClient.GET('/projects/{id}', {
        params: { path: { id: projectId } },
        cache: 'no-store',
      });
      if (!data) throw new ApiError(classifyError(response.status, error));
      return data;
    },
  });
}

/** Read-only lease state: `null` means no active lease (204). */
export function useLeaseQuery(projectId: string) {
  return useQuery({
    queryKey: queryKeys.lease(projectId),
    queryFn: async (): Promise<LeaseState | null> => {
      const { data, error, response } = await apiClient.GET('/projects/{id}/lease', {
        params: { path: { id: projectId } },
      });
      if (response.status === 204) return null;
      if (!data) throw new ApiError(classifyError(response.status, error));
      return data;
    },
  });
}

export function useRevisionBundleQuery(projectId: string, resources: readonly ResourceKey[]) {
  return useQuery({
    queryKey: queryKeys.revisionBundle(projectId, resources),
    queryFn: (): Promise<LoadRevisionBundleResult> => loadRevisionBundle({ projectId, resources }),
  });
}

export function useNetConnectivityQuery(projectId: string, netId: string | null) {
  return useQuery({
    queryKey: queryKeys.connectivity(projectId, netId ?? ''),
    queryFn: async (): Promise<ConnectivityResponse> => {
      if (!netId) throw new Error('netId is null');
      const { data, error, response } = await apiClient.GET(
        '/projects/{id}/nets/{netId}/connectivity',
        { params: { path: { id: projectId, netId } }, cache: 'no-store' },
      );
      if (!data) throw new ApiError(classifyError(response.status, error));
      return data;
    },
    enabled: netId !== null,
  });
}

export function usePartTypeQuery(partTypeId: string | null, version: number | null) {
  return useQuery({
    queryKey: queryKeys.partType(partTypeId ?? '', version ?? 0),
    queryFn: async (): Promise<PartType> => {
      if (!partTypeId || version === null) throw new Error('part type not selected');
      const { data, error, response } = await apiClient.GET('/part-types/{id}/versions/{version}', {
        params: { path: { id: partTypeId, version } },
      });
      if (!data) throw new ApiError(classifyError(response.status, error));
      return data;
    },
    enabled: partTypeId !== null && version !== null,
  });
}

export function useCreateProject() {
  return useMutation({
    mutationFn: async (name: string): Promise<ProjectSnapshot> => {
      const { data, error, response } = await apiClient.POST('/projects', {
        body: { name },
      });
      if (!data) throw new ApiError(classifyError(response.status, error));
      return data;
    },
  });
}
