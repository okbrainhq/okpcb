/// <reference types="vite/client" />

// The only environment variable the browser may read. Defaults to the
// same-origin `/api/v1`; the origin itself is known only to the Vite/reverse
// proxy, never to application code.
interface ImportMetaEnv {
  readonly VITE_OKPCB_API_BASE?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
