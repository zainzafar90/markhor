import { lazy, Suspense, useCallback, useState, type ReactElement } from "react";

import { ShellResizeHandle } from "./shell-resize-handle.tsx";
import { usePaneFocus } from "./use-pane-focus.ts";
import type { ReferenceDir } from "../contract/project-contract.ts";
import type { ChatWorkspace } from "./chat-workspace.ts";
import type { PanelTab, RightPane as Pane } from "./panel-memory.ts";

const SessionPanel = lazy(() =>
  import("../git/session-panel.tsx").then((module) => ({ default: module.SessionPanel })),
);
const DiffPane = lazy(() =>
  import("../git/diff-pane.tsx").then((module) => ({ default: module.DiffPane })),
);

const PrPane = lazy(() =>
  import("../pull-requests/pr-pane.tsx").then((module) => ({ default: module.PrPane })),
);
const FileTreePane = lazy(() =>
  import("../file-tree/file-tree-pane.tsx").then((module) => ({ default: module.FileTreePane })),
);
const TerminalPane = lazy(() =>
  import("../terminal/terminal-pane.tsx").then((module) => ({ default: module.TerminalPane })),
);
const PreviewPane = lazy(() =>
  import("../preview/preview-pane.tsx").then((module) => ({ default: module.PreviewPane })),
);

const NO_REFERENCES: readonly ReferenceDir[] = [];

/* a column when the chat keeps its floor, else a sheet */
export function RightPane(props: {
  pane: Exclude<Pane, "closed">;
  conversationId: string;
  workspace: ChatWorkspace;
  onOpenTab(tab: PanelTab): void;
  onCloseTab(tab: PanelTab): void;
  onClose(): void;
  inert: boolean;
  onSearchProject: (() => void) | null;
}): ReactElement {
  const root = usePaneFocus(props.pane, props.conversationId, props.onClose);
  const [address, setAddress] = useState<string | null>(null);
  const { onOpenTab } = props;
  const openPreview = useCallback(
    (url: string) => {
      setAddress(url);
      onOpenTab("preview");
    },
    [onOpenTab],
  );
  const addressUsed = useCallback(() => setAddress(null), []);

  return (
    <div ref={root} className="right-pane" data-pane={props.pane} inert={props.inert}>
      <button
        type="button"
        className="sheet-backdrop"
        aria-label="Close panel"
        onClick={props.onClose}
      />
      <Suspense fallback={<p className="boot-status">Loading…</p>}>
        {props.pane === "diff" && (
          <DiffPane
            conversationId={props.conversationId}
            envLabel={props.workspace.envLabel}
            onBack={() => props.onCloseTab("diff")}
            onClose={props.onClose}
          />
        )}
        {props.pane === "pr" && (
          <PrPane
            conversationId={props.conversationId}
            projectId={props.workspace.summary?.project_id ?? null}
            envLabel={props.workspace.envLabel}
            onBack={() => props.onCloseTab("pr")}
            onClose={props.onClose}
          />
        )}
        {props.pane === "files" && (
          <FileTreePane
            key={props.conversationId}
            conversationId={props.conversationId}
            references={props.workspace.project?.references ?? NO_REFERENCES}
            onBack={() => props.onCloseTab("files")}
            onSearchProject={props.onSearchProject}
          />
        )}
        {props.pane === "terminal" && (
          <TerminalPane
            key={props.conversationId}
            conversationId={props.conversationId}
            onBack={() => props.onCloseTab("terminal")}
            onOpenPreview={openPreview}
          />
        )}
        {props.pane === "preview" && (
          <PreviewPane
            key={props.conversationId}
            conversationId={props.conversationId}
            intent={address}
            onIntentUsed={addressUsed}
            onBack={() => props.onCloseTab("preview")}
          />
        )}
        {props.pane === "panel" && (
          <SessionPanel
            key={props.conversationId}
            conversationId={props.conversationId}
            workspace={props.workspace}
            onOpenDiff={() => props.onOpenTab("diff")}
            onOpenPr={() => props.onOpenTab("pr")}
            onOpenFiles={() => props.onOpenTab("files")}
            onOpenTab={props.onOpenTab}
            onOpenPreview={openPreview}
            onClose={props.onClose}
          />
        )}
      </Suspense>
      <ShellResizeHandle kind="panel" />
    </div>
  );
}
