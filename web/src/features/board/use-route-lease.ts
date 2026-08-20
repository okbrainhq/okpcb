// Lease lifecycle for long-edit tools (phase8 §9). Acquires the cooperative
// project lease when a route/via tool becomes active, renews ahead of expiry,
// and releases best-effort on tool exit/unmount. Selection/viewport state stays
// usable in read-only mode even if the lease is lost.

import { useEffect, useMemo, useRef } from 'react';
import { apiLeaseTransport } from '../../api/mutations';
import { LeaseSession, sessionAuthor } from '../../operations/lease-session';

/**
 * Hold (and renew) the project lease while `active` is true. Returns nothing:
 * acquisition/renewal failures are swallowed here so the edit tool can degrade
 * to read-only without crashing; the commit path enforces lease conflicts
 * independently.
 */
export function useRouteLease(projectId: string, active: boolean): void {
  const author = useMemo(() => sessionAuthor(), []);
  const sessionRef = useRef<LeaseSession | null>(null);

  useEffect(() => {
    if (!active) return;
    const session = new LeaseSession(projectId, {
      transport: apiLeaseTransport,
      author,
    });
    sessionRef.current = session;
    void session.acquire().catch(() => {
      // Lease could not be acquired (e.g. another author). The editor remains
      // usable in read-only mode; commits will surface LEASE_CONFLICT.
    });

    return () => {
      sessionRef.current = null;
      void session.release().catch(() => {
        // Best-effort release; server expiry is the correctness backstop.
      });
      session.dispose();
    };
  }, [projectId, active, author]);
}
