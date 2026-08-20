import { setupServer } from 'msw/node';

// A single MSW server for the whole run. Handlers are installed per test via
// `server.use(...)`. `onUnhandledRequest: 'error'` (configured in the setup
// file) turns any request that escapes the typed client into a hard failure.
export const server = setupServer();
