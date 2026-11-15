import { Suspense, useMemo, useState, type ReactElement } from "react";

import { PagePane } from "../agent-pages/page-pane.tsx";
import { useCanvasAvailable } from "../agent-canvas/pane/canvas-availability.ts";
import { SessionPanel } from "../git/session-panel.tsx";
import { DiffPane, FileTreePane, PreviewPane } from "./pane-chunks.ts";
import { DiffSkeleton, FileTreeSkeleton, PreviewSkeleton } from "./pane-skeletons.tsx";
import { ShellResizeHandle } from "./shell-resize-handle.tsx";
import { askToLeave } from "../file-editor/file-editor-leave.ts";
import { PanelTabsContext, type PanelTabId } from "./panel-tabs.tsx";
import { usePaneFocus } from "./use-pane-focus.ts";
import { folderName } from "../terminal/terminal-shell-model.ts";
import type { ReferenceDir } from "../contract/workspace/project-contract.ts";
import type { ChatWorkspace } from "./chat-workspace.ts";
import { lazyPane } from "../ui/lazy-pane.tsx";
import type { PanelTab, RightPane as Pane } from "./panel-memory.ts";

const PrPane = lazyPane(
  () => import("../pull-requests/pane/pr-pane.tsx"),
  (module) => module.PrPane,
  { fallback: <PaneFallback pane="pr" /> },
);
const CanvasPane = lazyPane(
  () => import("../agent-canvas/pane/canvas-pane.tsx"),
  (module) => module.CanvasPane,
);
const TerminalPane = lazyPane(
  () => import("../terminal/terminal-pane.tsx"),
  (module) => module.TerminalPane,
);

function PaneFallback(props: { pane: Exclude<Pane, "closed"> }): ReactElement | null {
  if (props.pane === "files") {
    return <FileTreeSkeleton />;
  }

  return props.pane === "diff" || props.pane === "pr" ? <DiffSkeleton /> : null;
}

const NO_REFERENCES: readonly ReferenceDir[] = [];

/* tabs must not drop a shell or page */
function useKeptPane(shown: boolean, conversationId: string): boolean {
  const [kept, setKept] = useState<string | null>(null);

  if (shown && kept !== conversationId) {
    setKept(conversationId);
  }

  return shown || kept === conversationId;
}

/* column if chat keeps its floor, else sheet */
export function RightPane(props: {
  pane: Exclude<Pane, "closed">;
  conversationId: string;
  workspace: ChatWorkspace;
  onOpenTab(tab: PanelTab): void;
  onCloseTab(tab: PanelTab): void;
  onClose(): void;
  inert: boolean;
  onSearchProject: (() => void) | null;
  address: string | null;
  onOpenAddress(address: string): void;
  onAddressUsed(): void;
}): ReactElement {
  const root = usePaneFocus(props.pane, props.conversationId, props.onClose);
  const { onOpenTab } = props;
  const openPreview = props.onOpenAddress;
  const { pane, onCloseTab, onClose: onClosePane } = props;
  const terminalKept = useKeptPane(pane === "terminal", props.conversationId);
  const previewKept = useKeptPane(pane === "preview", props.conversationId);
  const canvas = useCanvasAvailable(props.conversationId);
  const tabs = useMemo(
    () => ({
      pane,
      canvas,
      select: (id: PanelTabId) => {
        const go = (): void => {
          if (id !== "panel") {
            onOpenTab(id);
          } else if (pane !== "panel") {
            onCloseTab(pane);
          }
        };

        if (id === pane) {
          return;
        }

        if (pane === "files") {
          void askToLeave().then((leave) => leave && go());
        } else {
          go();
        }
      },
      close: onClosePane,
    }),
    [pane, canvas, onOpenTab, onCloseTab, onClosePane],
  );

  return (
    <PanelTabsContext value={tabs}>
      <div ref={root} className="right-pane" data-pane={props.pane} inert={props.inert}>
        <button
          type="button"
          className="sheet-backdrop"
          aria-label="Close panel"
          onClick={props.onClose}
        />
        <Suspense fallback={<PaneFallback pane={props.pane} />}>
          {props.pane === "diff" && (
            <DiffPane
              conversationId={props.conversationId}
              envLabel={props.workspace.envLabel}
              onClose={props.onClose}
            />
          )}
          {props.pane === "pr" && (
            <PrPane
              conversationId={props.conversationId}
              projectId={props.workspace.summary?.project_id ?? null}
              envLabel={props.workspace.envLabel}
              onClose={props.onClose}
            />
          )}
          {props.pane === "page" && <PagePane conversationId={props.conversationId} />}
          {props.pane === "canvas" && (
            <CanvasPane key={props.conversationId} conversationId={props.conversationId} />
          )}
          {props.pane === "files" && (
            <FileTreePane
              key={props.conversationId}
              conversationId={props.conversationId}
              references={props.workspace.project?.references ?? NO_REFERENCES}
              onSearchProject={props.onSearchProject}
            />
          )}
          {props.pane === "panel" && (
            <SessionPanel
              key={props.conversationId}
              conversationId={props.conversationId}
              workspace={props.workspace}
              onOpenDiff={() => props.onOpenTab("diff")}
              onOpenPr={() => props.onOpenTab("pr")}
              onOpenTab={props.onOpenTab}
              onOpenPreview={openPreview}
              onClose={props.onClose}
            />
          )}
        </Suspense>
        {terminalKept && (
          <Suspense fallback={null}>
            <TerminalPane
              key={props.conversationId}
              conversationId={props.conversationId}
              hidden={props.pane !== "terminal"}
              folder={folderName(props.workspace.project?.path)}
              onOpenPreview={openPreview}
            />
          </Suspense>
        )}
        {previewKept && (
          <Suspense fallback={<PreviewSkeleton hidden={props.pane !== "preview"} />}>
            <PreviewPane
              key={props.conversationId}
              conversationId={props.conversationId}
              hidden={props.pane !== "preview"}
              intent={props.address}
              onIntentUsed={props.onAddressUsed}
            />
          </Suspense>
        )}
        <ShellResizeHandle kind="panel" />
      </div>
    </PanelTabsContext>
  );
}
