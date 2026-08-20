export interface RevisionBadgeProps {
  readonly revision: number | null;
  readonly stale?: boolean;
}

/** Displays the coherent head revision, or a stale/unknown marker. */
export function RevisionBadge({ revision, stale = false }: RevisionBadgeProps) {
  const label =
    revision === null || !Number.isSafeInteger(revision) ? 'unknown' : `rev ${revision}`;
  const className = stale ? 'revision-badge revision-badge--stale' : 'revision-badge';
  return (
    <span className={className} title={stale ? 'Stale: a newer revision may exist' : undefined}>
      {stale ? `${label} (stale)` : label}
    </span>
  );
}
