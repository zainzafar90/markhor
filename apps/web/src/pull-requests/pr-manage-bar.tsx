import { useState, type ReactElement } from "react";

import { PrEditPanel } from "./pr-edit-panel.tsx";
import { PrMergeSection } from "./pr-merge-section.tsx";
import { usePrScope } from "./pr-scope.ts";
import { PrStateActions } from "./pr-state-actions.tsx";
import { usePrWriter } from "./pr-write-state.ts";
import "../styles/pr-manage.css";

export function PrManageBar(): ReactElement {
  const scope = usePrScope();
  const writer = usePrWriter(scope.projectId, scope.number, scope.envLabel);
  const [editing, setEditing] = useState(false);
  const sending = writer.state.kind === "sending";

  return (
    <section className="pr-manage" aria-label="Manage pull request">
      <div className="pr-manage-row">
        <PrStateActions writer={writer} />
        <button
          type="button"
          className="button small"
          aria-expanded={editing}
          disabled={!scope.online || sending}
          title={scope.online ? undefined : `${scope.envLabel} is offline.`}
          onClick={() => {
            writer.reset();
            setEditing(!editing);
          }}
        >
          Edit title and description
        </button>
      </div>
      {editing && <PrEditPanel writer={writer} onClose={() => setEditing(false)} />}
      {sending && (
        <p className="panel-muted" role="status" aria-busy="true">
          Waiting for GitHub…
        </p>
      )}
      {writer.state.kind === "failed" && (
        <p className="pr-failure" role="alert">
          {writer.state.message}
        </p>
      )}
      <PrMergeSection />
    </section>
  );
}
