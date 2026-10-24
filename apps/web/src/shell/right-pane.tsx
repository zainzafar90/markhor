import { lazy, Suspense, type ReactElement } from "react";

import type { ChatWorkspace } from "./chat-workspace.ts";
import type { RightPane as Pane } from "./use-panel-state.ts";

const SessionPanel = lazy(() =>
  import("../git/session-panel.tsx").then((module) => ({ default: module.SessionPanel })),
);
const DiffPane = lazy(() =>
  import("../git/diff-pane.tsx").then((module) => ({ default: module.DiffPane })),
);

/* a column on desktop, a sheet on phones */
export function RightPane(props: {
  pane: Exclude<Pane, "closed">;
  conversationId: string;
  workspace: ChatWorkspace;
  onOpenDiff(): void;
  onCloseDiff(): void;
  onClose(): void;
}): ReactElement {
  return (
    <div className="right-pane" data-pane={props.pane}>
      <button
        type="button"
        className="sheet-backdrop"
        aria-label="Close panel"
        onClick={props.onClose}
      />
      <Suspense fallback={<p className="boot-status">Loading…</p>}>
        {props.pane === "diff" ? (
          <DiffPane
            conversationId={props.conversationId}
            envLabel={props.workspace.envLabel}
            onBack={props.onCloseDiff}
            onClose={props.onClose}
          />
        ) : (
          <SessionPanel
            key={props.conversationId}
            conversationId={props.conversationId}
            workspace={props.workspace}
            onOpenDiff={props.onOpenDiff}
            onClose={props.onClose}
          />
        )}
      </Suspense>
    </div>
  );
}
