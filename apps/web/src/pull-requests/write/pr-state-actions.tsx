import { useState, type ReactElement } from "react";

import type { PrWrite } from "../../contract/git/pull-request-write-contract.ts";
import { manageActions, type ManageAction } from "./pr-manage-model.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import type { PrWriter } from "./pr-write-state.ts";
import { prWriteAllowed } from "./pr-write-allowed.ts";

const LABELS: Record<ManageAction, string> = {
  ready: "Mark ready for review",
  draft: "Convert to draft",
  close: "Close",
  reopen: "Reopen",
};

const WRITES: Record<ManageAction, PrWrite> = {
  ready: { kind: "ready", ready: true },
  draft: { kind: "ready", ready: false },
  close: { kind: "open", open: false },
  reopen: { kind: "open", open: true },
};

export function PrStateActions(props: { writer: PrWriter }): ReactElement | null {
  const scope = usePrScope();
  const { writer } = props;
  const [confirming, setConfirming] = useState(false);
  const actions = manageActions(scope.detail.header.state);
  const locked = !prWriteAllowed(scope.online, writer.state.kind === "sending");

  function run(action: ManageAction): void {
    if (locked) {
      return;
    }

    setConfirming(false);
    void writer.send(WRITES[action], scope.head);
  }

  if (actions.length === 0) {
    return null;
  }

  return (
    <>
      {actions.map((action) => (
        <button
          key={action}
          type="button"
          className="button small"
          disabled={locked}
          title={scope.online ? undefined : `${scope.envLabel} is offline.`}
          onClick={() => (action === "close" ? setConfirming(true) : run(action))}
        >
          {LABELS[action]}
        </button>
      ))}
      {confirming && (
        <div className="pr-manage-confirm" role="alertdialog" aria-label="Close pull request">
          <p>Close pull request #{scope.number}? Nothing is merged, and you can reopen it later.</p>
          <button type="button" className="button small" onClick={() => setConfirming(false)}>
            Keep open
          </button>
          <button
            type="button"
            className="button small primary"
            disabled={locked}
            onClick={() => run("close")}
          >
            Close pull request
          </button>
        </div>
      )}
    </>
  );
}
