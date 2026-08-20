export interface ErrorNoticeProps {
  readonly message: string;
  readonly detail?: string;
}

/** Inline, non-modal error surface announced through an ARIA live region. */
export function ErrorNotice({ message, detail }: ErrorNoticeProps) {
  return (
    <div className="error-notice" role="alert" aria-live="polite">
      <strong>{message}</strong>
      {detail ? <pre>{detail}</pre> : null}
    </div>
  );
}
