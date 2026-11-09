import type { ReactElement } from "react";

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

function useLocked(writer: PrWriter): boolean {
  const scope = usePrScope();

  return !prWriteAllowed(scope.online, writer.state.kind === "sending");
}

/* menu rows; close asks first */
export function PrStateMenuItems(props: { writer: PrWriter; onAskClose(): void }): ReactElement {
  const scope = usePrScope();
  const { writer } = props;
  const locked = useLocked(writer);

  return (
    <>
      {manageActions(scope.detail.header.state).map((action) => (
        <button
          key={action}
          type="button"
          className="icon-button"
          aria-label={LABELS[action]}
          disabled={locked}
          title={scope.online ? undefined : `${scope.envLabel} is offline.`}
          onClick={() =>
            action === "close" ? props.onAskClose() : void writer.send(WRITES[action], scope.head)
          }
        />
      ))}
    </>
  );
}

export function PrCloseConfirm(props: { writer: PrWriter; onDone(): void }): ReactElement {
  const scope = usePrScope();
  const { writer } = props;
  const locked = useLocked(writer);

  return (
    <div className="pr-manage-confirm" role="alertdialog" aria-label="Close pull request">
      <p>Close pull request #{scope.number}? Nothing is merged, and you can reopen it later.</p>
      <button type="button" className="button small" onClick={props.onDone}>
        Keep open
      </button>
      <button
        type="button"
        className="button small primary"
        disabled={locked}
        onClick={() => {
          props.onDone();
          void writer.send(WRITES.close, scope.head);
        }}
      >
        Close pull request
      </button>
    </div>
  );
}
