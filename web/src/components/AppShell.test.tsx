import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it } from 'vitest';
import { renderApp } from '../test/render';
import { projectHandlers } from '../test/handlers';
import { server } from '../test/server';
import { makeProjectFixture } from '../test/fixtures';

describe('AppShell', () => {
  beforeEach(() => {
    server.use(...projectHandlers(makeProjectFixture()));
  });

  it('loads a coherent revision and renders the header', async () => {
    renderApp(['/projects/proj_1/board']);
    expect(await screen.findByText('Demo board')).toBeInTheDocument();
    expect(await screen.findByText('rev 1')).toBeInTheDocument();
    expect(screen.getByText('no lease')).toBeInTheDocument();
  });

  it('shows parts panel data when toggled', async () => {
    const user = userEvent.setup();
    renderApp(['/projects/proj_1/board']);
    await screen.findByText('Demo board');

    await user.click(screen.getByRole('button', { name: 'Parts' }));

    expect(await screen.findByText('R1')).toBeInTheDocument();
    expect(screen.getByText('C1')).toBeInTheDocument();
  });
});
