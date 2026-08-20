import { defineConfig, loadEnv } from 'vite';
import react from '@vitejs/plugin-react';

// The browser never knows the Axum origin. `/api/v1` is proxied server-side to
// `OKPCB_API_ORIGIN` (default loopback) without rewriting the path prefix, so
// raw response bodies and `Content-Disposition` headers are preserved and no
// CORS or credentials are introduced.
export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, process.cwd(), '');
  const apiOrigin = env.OKPCB_API_ORIGIN || 'http://127.0.0.1:8080';

  const proxy = {
    '/api/v1': {
      target: apiOrigin,
      changeOrigin: true,
    },
  };

  return {
    plugins: [react()],
    server: { proxy },
    preview: { proxy },
    build: {
      outDir: 'dist',
      sourcemap: false,
    },
  };
});
