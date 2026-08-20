// Shared coherent-bundle context passed from the app shell to the active view
// through React Router's `<Outlet context={...}>`.

import type { LoadRevisionBundleResult, ResourceKey } from '../../api/revision-bundle';

export interface BundleContextValue {
  readonly projectId: string;
  readonly result: LoadRevisionBundleResult | undefined;
  readonly isPending: boolean;
}

export const BOARD_VIEW_RESOURCES: readonly ResourceKey[] = [
  'board',
  'copper',
  'ratsnest',
  'checks',
  'boardSvg',
  'parts',
  'nets',
];

export const WIRING_VIEW_RESOURCES: readonly ResourceKey[] = [
  'wiringSvg',
  'parts',
  'nets',
  'checks',
  'board',
];
