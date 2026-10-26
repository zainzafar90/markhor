import type { ReactElement } from "react";

/* placeholder; the PR read lane replaces this body */
export function PrPane(props: { conversationId: string; onBack(): void }): ReactElement {
  return (
    <aside className="diff-pane" aria-label="Pull request">
      <header className="session-panel-head">
        <button type="button" className="button small quiet" onClick={props.onBack}>
          ← Session
        </button>
        <h2 className="label">Pull request</h2>
      </header>
      <p className="panel-muted">The pull request pane is not built yet.</p>
    </aside>
  );
}
