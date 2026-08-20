import createClient from 'openapi-fetch';
import type { paths } from './generated/v1';

// Same-origin base path. Never an absolute cross-origin URL: the editor is a
// same-origin client and Vite (or the production reverse proxy) owns the
// `/api/v1` -> Axum mapping. `openapi-fetch` constructs `new Request(url)`,
// which requires an absolute URL, so the relative base is resolved against the
// document origin (which is the same origin that proxies `/api/v1`, never a
// loopback Axum address).
export const API_BASE: string = new URL(
  import.meta.env.VITE_OKPCB_API_BASE || '/api/v1',
  window.location.origin,
).toString();

// One typed fetch runtime for the whole app. Mutable projections and SVGs are
// fetched with `cache: 'no-store'` per request (see the query hooks), so the
// client only fixes the base URL and the accepted media types.
//
// `fetch` is resolved from `globalThis` at request time (not captured when the
// client is created) so test/proxy harnesses that patch `globalThis.fetch`
// after module load — such as MSW — can intercept requests.
export const apiClient = createClient<paths>({
  baseUrl: API_BASE,
  fetch: (input) => globalThis.fetch(input),
  headers: {
    Accept: 'application/json, image/svg+xml, text/csv, application/zip',
  },
});
