import type { ReactElement } from "react";

/* placeholder; the file browser lane replaces this body */
export function FileTreePane(props: { conversationId: string; onBack(): void }): ReactElement {
  return (
    <aside className="diff-pane" aria-label="Files">
      <header className="session-panel-head">
        <button type="button" className="button small quiet" onClick={props.onBack}>
          ← Session
        </button>
        <h2 className="label">Files</h2>
      </header>
      <p className="panel-muted">The file browser is not built yet.</p>
    </aside>
  );
}
