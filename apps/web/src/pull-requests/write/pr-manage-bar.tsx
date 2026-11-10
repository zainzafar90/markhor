import { useState, type ReactElement } from "react";

import { HeaderOverflow } from "../../shell/pane-header-overflow.tsx";
import { PrEditPanel } from "./pr-edit-panel.tsx";
import { PrPeoplePanel } from "./people/pr-people-panel.tsx";
import { PrHostActions } from "./host/pr-host-actions.tsx";
import { PrMergeSection } from "./pr-merge-section.tsx";
import { usePrScope } from "../pane/pr-scope.ts";
import { PrCloseConfirm, PrStateMenuItems } from "./pr-state-actions.tsx";
import { usePrWriter } from "./pr-write-state.ts";
import "../../styles/pr-manage.css";

export function PrManageBar(): ReactElement {
  const scope = usePrScope();
  const writer = usePrWriter();
  const [editing, setEditing] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const sending = writer.state.kind === "sending";
  const failure = problem ?? (writer.state.kind === "failed" ? writer.state.message : null);

  return (
    <section className="pr-manage" aria-label="Manage pull request">
      <div className="pr-manage-row">
        <PrMergeSection />
        <div className="pr-manage-menu">
          <HeaderOverflow label="More pull request actions">
            <PrStateMenuItems writer={writer} onAskClose={() => setConfirming(true)} />
            <button
              type="button"
              className="icon-button"
              aria-label="Edit title and description"
              aria-expanded={editing}
              disabled={!scope.online || sending}
              title={scope.online ? undefined : `${scope.envLabel} is offline.`}
              onClick={() => {
                writer.reset();
                setEditing(!editing);
              }}
            />
          </HeaderOverflow>
        </div>
      </div>
      <PrHostActions writer={writer} />
      <PrPeoplePanel writer={writer} onProblem={setProblem} />
      {confirming && <PrCloseConfirm writer={writer} onDone={() => setConfirming(false)} />}
      {editing && <PrEditPanel writer={writer} onClose={() => setEditing(false)} />}
      {sending && (
        <p className="panel-muted" role="status" aria-busy="true">
          Waiting for GitHub…
        </p>
      )}
      <div className="pr-failure-slot">
        {failure !== null && (
          <p className="pr-failure" role="alert">
            {failure}
          </p>
        )}
      </div>
    </section>
  );
}
