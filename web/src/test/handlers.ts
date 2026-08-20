// MSW handlers for a coherent project fixture. Every request the revision
// barrier issues (double head read + projections + SVG) is covered, so any
// unexpected request is caught by `onUnhandledRequest: 'error'`.

import { http, HttpResponse } from 'msw';
import { makeConnectivityResponse } from './fixtures';
import type { ProjectFixture } from './fixtures';

const BASE = '/api/v1';

export function projectHandlers(fixture: ProjectFixture) {
  const id = fixture.snapshot.id;
  const revision = fixture.snapshot.revision;

  return [
    http.get(`${BASE}/projects/:id`, () =>
      HttpResponse.json(fixture.snapshot, { headers: { ETag: `"rev-${revision}"` } }),
    ),
    http.post(`${BASE}/projects`, () => HttpResponse.json(fixture.snapshot, { status: 201 })),
    http.get(`${BASE}/projects/:id/lease`, () => {
      if (fixture.lease) return HttpResponse.json(fixture.lease);
      return new HttpResponse(null, { status: 204 });
    }),
    http.get(`${BASE}/projects/:id/parts`, () => HttpResponse.json(fixture.parts)),
    http.get(`${BASE}/projects/:id/nets`, () => HttpResponse.json(fixture.nets)),
    http.get(`${BASE}/projects/:id/nets/:netId/connectivity`, ({ params }) =>
      HttpResponse.json(makeConnectivityResponse(id, revision, String(params.netId))),
    ),
    http.get(`${BASE}/projects/:id/board`, () => HttpResponse.json(fixture.board)),
    http.get(`${BASE}/projects/:id/copper`, () => HttpResponse.json(fixture.copper)),
    http.get(`${BASE}/projects/:id/ratsnest`, () => HttpResponse.json(fixture.ratsnest)),
    http.get(`${BASE}/projects/:id/checks`, () => HttpResponse.json(fixture.checks)),
    http.get(
      `${BASE}/projects/:id/render/board.svg`,
      () => new HttpResponse(fixture.boardSvg, { headers: { 'Content-Type': 'image/svg+xml' } }),
    ),
    http.get(
      `${BASE}/projects/:id/render/wiring.svg`,
      () => new HttpResponse(fixture.wiringSvg, { headers: { 'Content-Type': 'image/svg+xml' } }),
    ),
  ];
}
