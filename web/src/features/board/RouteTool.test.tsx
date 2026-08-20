import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { http, HttpResponse } from 'msw';
import { beforeEach, describe, expect, it } from 'vitest';
import { renderWithProviders } from '../../test/render';
import { server } from '../../test/server';
import { makeProjectFixture, toRevisionBundle } from '../../test/fixtures';
import { useRouteStore } from './route-store';
import { RouteTool } from './RouteTool';

const BASE = '/api/v1';

function candidateCheckResponse() {
  return {
    legal: true,
    collisions: [],
    diagnostics: [],
    connectivity_delta: { joined: [], split: [] },
  };
}

describe('RouteTool stale-plan invalidation', () => {
  beforeEach(() => {
    server.use(
      http.post(`${BASE}/projects/:id/lease`, () =>
        HttpResponse.json({
          author: 'human:web:s',
          acquired_at: Date.now(),
          expires_at: Date.now() + 60_000,
        }),
      ),
      http.delete(`${BASE}/projects/:id/lease`, () => new HttpResponse(null, { status: 204 })),
      http.post(`${BASE}/projects/:id/copper/candidates/check`, () =>
        HttpResponse.json(candidateCheckResponse()),
      ),
    );
  });

  it('clears the checked plan when the draft changes after Check', async () => {
    const store = useRouteStore.getState();
    store.setTool('route');
    store.setRouteNet('net_1');
    store.beginRoute({ x_um: 0, y_um: 0 });
    store.addVertex({ x_um: 1000, y_um: 0 });

    renderWithProviders(
      <RouteTool
        projectId="proj_1"
        revision={1}
        bundle={toRevisionBundle(makeProjectFixture())}
      />,
    );

    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Check' }));

    // A successful candidate check arms the Commit button.
    await waitFor(() => {
      expect(screen.getByRole('button', { name: 'Commit' })).toBeEnabled();
    });

    // Edit the draft after checking (a new vertex on the current trace).
    useRouteStore.getState().addVertex({ x_um: 2000, y_um: 0 });

    // The stale plan is invalidated, so Commit is disabled until re-checked.
    await waitFor(() => {
      expect(screen.getByRole('button', { name: 'Commit' })).toBeDisabled();
    });
  });
});
