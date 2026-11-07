import type { ReactElement } from "react";

import { BranchMenu } from "../git/branch-menu.tsx";
import { CommitBox } from "../git/commit-box.tsx";
import { MergeSplitButton } from "../git/merge-split-button.tsx";
import { shipActions } from "../git/ship-actions.ts";
import { ShipResult } from "../git/ship-result.tsx";
import type { Ship } from "../git/use-ship.ts";
import type { Tray } from "./changes-more-menu.tsx";

export function ChangesTray(props: {
  conversationId: string;
  ship: Ship;
  tray: Tray;
  title: string;
  envLabel: string;
  online: boolean;
  setTray(tray: Tray): void;
}): ReactElement | null {
  const { ship, tray, setTray } = props;
  const { status, draft } = ship;
  const mergeReason =
    status && (shipActions(status, props).find((each) => each.id === "merge")?.reason ?? null);

  return (
    <>
      {tray === "merge" && status !== null && (
        <div className="details-tray">
          <MergeSplitButton
            conversationId={props.conversationId}
            reason={mergeReason ?? null}
            busy={ship.busy}
            onMerge={(method) => {
              setTray("none");
              ship.merge(method);
            }}
          />
          <button type="button" className="details-text-button" onClick={() => setTray("none")}>
            Close
          </button>
        </div>
      )}
      {tray === "branch" && status !== null && (
        <div className="details-tray">
          <BranchMenu
            startOpen
            conversationId={props.conversationId}
            current={status.branch}
            disabled={ship.busy || !props.online}
            onSwitch={(name) => {
              setTray("none");
              ship.run({ action: "switch", body: { name } });
            }}
            onCreate={(name) => {
              setTray("none");
              ship.run({ action: "branch", body: { name } });
            }}
          />
        </div>
      )}
      {draft !== null && status !== null && (
        <div className="details-tray">
          <CommitBox
            title={props.title}
            draft={draft}
            onDraft={ship.setDraft}
            files={status.files}
            truncated={status.files_truncated}
            busy={ship.busy}
            onCancel={() => ship.setDraft(null)}
            onCommit={(body) => {
              ship.setDraft(null);
              ship.run({ action: "commit", body });
            }}
          />
        </div>
      )}
      <ShipResult
        state={ship.state}
        progress={ship.progress}
        onAnswer={ship.answer}
        onDismiss={ship.reset}
      />
    </>
  );
}
