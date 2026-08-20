import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterAll, afterEach, beforeAll } from 'vitest';
import { server } from './src/test/server';
import { useEditorStore } from './src/state/editor-store';
import { useRouteStore } from './src/features/board/route-store';

// A single MSW server for the whole run. `onUnhandledRequest: 'error'` turns any
// request that escapes the typed client / registered handlers into a hard test
// failure, enforcing the "no persistent request" and "no direct fetch" rules.
beforeAll(() => server.listen({ onUnhandledRequest: 'error' }));
afterEach(() => {
  // Unmount rendered trees (auto-cleanup is only registered when vitest
  // globals are enabled, which this project intentionally does not use).
  cleanup();
  server.resetHandlers();
  // Ephemeral editor/route state is module-global; reset it between tests.
  useEditorStore.getState().reset();
  useRouteStore.getState().reset();
});
afterAll(() => server.close());
