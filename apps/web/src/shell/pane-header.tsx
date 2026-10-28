import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

import { TitleEditor } from "../conversations/title-editor.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { FolderSearchIcon, PanelIcon, ShareIcon } from "../art/icon.tsx";
import { SearchIcon } from "../conversations/sidebar-rail.tsx";
import { FIND_BUTTON_ID } from "../find/find-bar.tsx";
import { HarnessBadge } from "../harness/harness-badge.tsx";
import { SHARE_BUTTON_ID } from "../share/share-open.ts";
import { withHint } from "../shortcuts/shortcut-hint.ts";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { Tooltip } from "../ui/tooltip.tsx";
import { DeckProjectIcon } from "../deck/deck-project-icon.tsx";
import type { ChatWorkspace } from "./chat-workspace.ts";
import { DeskHeaderTools } from "./pane-header-desk.tsx";
import type { PanelTab } from "./panel-memory.ts";

/* double-click or F2 renames in place */
function HeaderTitle(props: {
  title: string;
  onRename?: (title: string) => Promise<string | null>;
}): ReactElement {
  const [editing, setEditing] = useState(false);
  const returnFocus = useRef(false);
  const heading = useRef<HTMLHeadingElement>(null);
  const { onRename } = props;

  useEffect(() => {
    if (!editing && returnFocus.current) {
      returnFocus.current = false;
      heading.current?.focus();
    }
  }, [editing]);

  if (!onRename) {
    return <h1 className="pane-title">{props.title}</h1>;
  }

  if (editing) {
    return (
      <TitleEditor
        className="pane-title-editor"
        initial={props.title}
        label="Conversation title"
        onSave={onRename}
        onDone={(refocus) => {
          returnFocus.current = refocus;
          setEditing(false);
        }}
      />
    );
  }

  return (
    <h1
      ref={heading}
      className="pane-title renamable"
      tabIndex={0}
      title="Double-click to rename"
      aria-keyshortcuts="F2"
      onDoubleClick={() => setEditing(true)}
      onKeyDown={(event) => {
        if (event.key === "F2") {
          event.preventDefault();
          setEditing(true);
        }
      }}
    >
      {props.title}
    </h1>
  );
}

export type PanelToggle = {
  open: boolean;
  toggle(): void;
  /* shows the session tab, whatever the panel showed */
  openSession(): void;
  openTab(tab: PanelTab): void;
};

export function PaneHeader(props: {
  crumb?: string | null;
  /* desktop: project icon, chips and ship buttons; marks the desktop header */
  desk?: { conversationId: string; workspace: ChatWorkspace };
  title: string;
  harness?: Harness | null;
  panel?: PanelToggle;
  onOpenDrawer: (() => void) | null;
  onFind?: () => void;
  onSearchProject?: () => void;
  onShare?: () => void;
  onRename?: (title: string) => Promise<string | null>;
  /* small status controls, before the actions */
  children?: ReactNode;
}): ReactElement {
  const findHint = useShortcutHint("find.chat");
  const searchHint = useShortcutHint("search.project");

  return (
    <header className="pane-header" data-desk={props.desk === undefined ? undefined : "true"}>
      {props.onOpenDrawer && (
        <button
          type="button"
          className="icon-button"
          aria-label="Open conversations"
          onClick={props.onOpenDrawer}
        >
          <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
            <path
              d="M2 4h12M2 8h12M2 12h12"
              stroke="currentColor"
              strokeWidth="1.5"
              strokeLinecap="round"
            />
          </svg>
        </button>
      )}
      {props.desk?.workspace.project && (
        <DeckProjectIcon
          projectId={props.desk.workspace.project.project_id}
          name={props.desk.workspace.project.name}
        />
      )}
      {props.crumb && <span className="pane-crumb label">{props.crumb}</span>}
      <HeaderTitle title={props.title} onRename={props.onRename} />
      {props.desk === undefined && <HarnessBadge harness={props.harness ?? null} />}
      {props.desk && (
        <DeskHeaderTools
          conversationId={props.desk.conversationId}
          workspace={props.desk.workspace}
          onOpenSession={() => props.panel?.openSession()}
        />
      )}
      {props.children}
      {props.onFind && (
        <Tooltip label={withHint("Find in chat", findHint)}>
          <button
            id={FIND_BUTTON_ID}
            type="button"
            className="icon-button"
            aria-label="Find in chat"
            aria-keyshortcuts={findHint?.aria}
            onClick={props.onFind}
          >
            <SearchIcon />
          </button>
        </Tooltip>
      )}
      {props.onSearchProject && (
        <Tooltip label={withHint("Search the project", searchHint)}>
          <button
            type="button"
            className="icon-button"
            aria-label="Search the project"
            aria-keyshortcuts={searchHint?.aria}
            onClick={props.onSearchProject}
          >
            <FolderSearchIcon />
          </button>
        </Tooltip>
      )}
      {props.onShare && (
        <Tooltip label="Share…">
          <button
            id={SHARE_BUTTON_ID}
            type="button"
            className="icon-button"
            aria-label="Share…"
            aria-haspopup="dialog"
            onClick={props.onShare}
          >
            <ShareIcon />
          </button>
        </Tooltip>
      )}
      {props.panel && (
        <Tooltip label="Session panel">
          <button
            type="button"
            className="icon-button"
            aria-label="Session panel"
            aria-pressed={props.panel.open}
            onClick={props.panel.toggle}
          >
            <PanelIcon />
          </button>
        </Tooltip>
      )}
    </header>
  );
}
