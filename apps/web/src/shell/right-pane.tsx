import {
  lazy,
  Suspense,
  useCallback,
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
} from "react";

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

const PANEL_TOGGLE = '.pane-header [aria-label="Session panel"]';

/* closing with focus inside hands it to the header toggle */
function useFocusReturn(): RefObject<HTMLDivElement | null> {
  const root = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const node = root.current;

    return () => {
      if (node?.contains(document.activeElement)) {
        document.querySelector<HTMLElement>(PANEL_TOGGLE)?.focus();
      }
    };
  }, []);

  return root;
}

/* Escape closes a sheet, never a column */
function closeSheetOnEscape(event: KeyboardEvent<HTMLDivElement>, close: () => void): void {
  const backdrop = event.currentTarget.querySelector(".sheet-backdrop");

  if (event.key !== "Escape" || event.defaultPrevented) {
    return;
  }

  if (backdrop instanceof HTMLElement && backdrop.offsetWidth > 0) {
    event.preventDefault();
    close();
  }
}

/* a column when the chat keeps its floor, else a sheet */
export function RightPane(props: {
  pane: Exclude<Pane, "closed">;
  conversationId: string;
  workspace: ChatWorkspace;
  onOpenDiff(): void;
  onOpenPr(): void;
  onOpenFiles(): void;
  onCloseDiff(): void;
  onClosePr(): void;
  onCloseFiles(): void;
  onOpenTab(tab: PanelTab): void;
  onCloseTab(tab: PanelTab): void;
  onClose(): void;
  onSearchProject: (() => void) | null;
}): ReactElement {
  const root = useFocusReturn();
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
    <div
      ref={root}
      className="right-pane"
      data-pane={props.pane}
      onKeyDown={(event) => closeSheetOnEscape(event, props.onClose)}
    >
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
            onBack={props.onCloseDiff}
            onClose={props.onClose}
          />
        )}
        {props.pane === "pr" && (
          <PrPane
            conversationId={props.conversationId}
            projectId={props.workspace.summary?.project_id ?? null}
            envLabel={props.workspace.envLabel}
            onBack={props.onClosePr}
            onClose={props.onClose}
          />
        )}
        {props.pane === "files" && (
          <FileTreePane
            key={props.conversationId}
            conversationId={props.conversationId}
            references={props.workspace.project?.references ?? NO_REFERENCES}
            onBack={props.onCloseFiles}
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
            onOpenDiff={props.onOpenDiff}
            onOpenPr={props.onOpenPr}
            onOpenFiles={props.onOpenFiles}
            onOpenTab={props.onOpenTab}
            onOpenPreview={openPreview}
            onClose={props.onClose}
          />
        )}
      </Suspense>
    </div>
  );
}
