import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import { ChecksPanel } from './ChecksPanel';
import { renderWithProviders } from '../../test/render';
import { makeProjectFixture, toRevisionBundle } from '../../test/fixtures';

describe('ChecksPanel', () => {
  it('renders the five sections and their status badges', async () => {
    renderWithProviders(<ChecksPanel bundle={toRevisionBundle(makeProjectFixture())} />);

    expect(await screen.findByText('ERC')).toBeInTheDocument();
    expect(screen.getByText('Placement')).toBeInTheDocument();
    expect(screen.getByText('DRC')).toBeInTheDocument();
    expect(screen.getByText('Route')).toBeInTheDocument();
    expect(screen.getByText('Fab')).toBeInTheDocument();
    expect(screen.getByText('fail')).toBeInTheDocument();
  });

  it('filtering by status never changes the section status', async () => {
    const user = userEvent.setup();
    renderWithProviders(<ChecksPanel bundle={toRevisionBundle(makeProjectFixture())} />);
    await screen.findByText('ERC');

    // Both the ERC error and the DRC warning are visible under "all".
    expect(screen.getByText('ERC_MISSING_PIN')).toBeInTheDocument();
    expect(screen.getByText('DRC_TIGHT')).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Errors' }));

    // The ERC error remains; the DRC warning is filtered out (presentation-only).
    expect(screen.getByText('ERC_MISSING_PIN')).toBeInTheDocument();
    expect(screen.queryByText('DRC_TIGHT')).not.toBeInTheDocument();

    // The ERC section status badge is unchanged.
    expect(screen.getByText('fail')).toBeInTheDocument();
  });
});
