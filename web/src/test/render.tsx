import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import type { ReactElement } from 'react';
import { App } from '../app/App';

/**
 * Render the full app with a fresh QueryClient and an in-memory router so each
 * test starts from a clean cache and a deterministic URL.
 */
export function renderApp(initialEntries: readonly string[]) {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <MemoryRouter initialEntries={[...initialEntries]}>
        <App />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

export function renderWithProviders(ui: ReactElement) {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <MemoryRouter initialEntries={['/projects/proj_1/board']}>{ui}</MemoryRouter>
    </QueryClientProvider>,
  );
}
