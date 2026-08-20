import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { Navigate, Route, Routes } from 'react-router-dom';
import { AppShell } from '../components/AppShell';
import { NewProjectPage } from '../features/projects/NewProjectPage';
import { BoardView } from '../features/board/BoardView';
import { WiringView } from '../features/wiring/WiringView';

// Projections are server-authoritative: never cached as if the browser owned
// them. Retry is off so the revision barrier and error taxonomy stay explicit.
const defaultQueryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: false,
      staleTime: 0,
      gcTime: 5 * 60 * 1000,
    },
  },
});

export interface AppProps {
  readonly client?: QueryClient;
}

export function App({ client = defaultQueryClient }: AppProps) {
  return (
    <QueryClientProvider client={client}>
      <Routes>
        <Route path="/" element={<Navigate to="/projects/new" replace />} />
        <Route path="/projects/new" element={<NewProjectPage />} />
        <Route path="/projects/:projectId" element={<AppShell />}>
          <Route index element={<Navigate to="board" replace />} />
          <Route path="board" element={<BoardView />} />
          <Route path="wiring" element={<WiringView />} />
        </Route>
        <Route path="*" element={<Navigate to="/projects/new" replace />} />
      </Routes>
    </QueryClientProvider>
  );
}
