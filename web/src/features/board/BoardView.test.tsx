import { fireEvent, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it } from 'vitest';
import { renderApp } from '../../test/render';
import { projectHandlers } from '../../test/handlers';
import { server } from '../../test/server';
import { makeProjectFixture } from '../../test/fixtures';
import { useEditorStore } from '../../state/editor-store';

describe('BoardView ephemeral interactions', () => {
  beforeEach(() => {
    server.use(...projectHandlers(makeProjectFixture()));
  });

  it('layer toggling, zoom, and selection produce zero persistent requests', async () => {
    const user = userEvent.setup();
    let requests = 0;
    server.events.on('request:start', () => {
      requests += 1;
    });

    renderApp(['/projects/proj_1/board']);
    await screen.findByText('Demo board');
    requests = 0;

    await user.click(screen.getByLabelText('F.Cu'));
    await user.click(screen.getByRole('button', { name: 'Zoom in' }));
    await user.click(screen.getByRole('button', { name: 'Fit' }));

    const pad = document.querySelector('[data-part-id="part_1"]');
    if (!pad) throw new Error('expected board pad element');
    fireEvent.click(pad);

    expect(useEditorStore.getState().selectedPartId).toBe('part_1');
    expect(requests).toBe(0);
  });
});
