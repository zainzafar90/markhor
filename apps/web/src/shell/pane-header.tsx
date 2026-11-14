import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

import { TitleEditor } from "../conversations/title-editor.tsx";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { BackgroundMark } from "../background/background-mark.tsx";
import { PanelIcon } from "../art/icon.tsx";
import { HarnessBadge } from "../harness/harness-badge.tsx";
import { Tooltip } from "../ui/tooltip.tsx";
import { DeckProjectIcon } from "../deck/card/deck-project-icon.tsx";
import type { ChatWorkspace } from "./chat-workspace.ts";
import { ChromeNav } from "./chrome-nav.tsx";
import { inMacApp } from "./shell-bridge.ts";
import { useSidebarHidden } from "./sidebar-collapse.ts";
import { HeaderActions } from "./pane-header-actions.tsx";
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
  /* the project name opens its settings */
  onCrumb?: () => void;
  desk?: { conversationId: string; workspace: ChatWorkspace; fresh: boolean };
  title: string;
  harness?: Harness | null;
  /* the agent left work running */
  backgroundTasks?: boolean;
  panel?: PanelToggle;
  onOpenDrawer: (() => void) | null;
  onFind?: () => void;
  onSearchProject?: () => void;
  onShare?: () => void;
  onRename?: (title: string) => Promise<string | null>;
  /* small status controls, before the actions */
  children?: ReactNode;
}): ReactElement {
  const mac = inMacApp();
  const sidebarHidden = useSidebarHidden();

  return (
    <header
      className="pane-header"
      data-desk={props.desk === undefined ? undefined : "true"}
      data-tauri-drag-region="deep"
    >
      {mac && sidebarHidden && <ChromeNav />}
      {props.onOpenDrawer && !mac && (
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
      {props.crumb && props.onCrumb ? (
        <button
          type="button"
          className="pane-crumb pane-crumb-link label"
          title="Project settings"
          aria-label={`Project settings for ${props.crumb}`}
          onClick={props.onCrumb}
        >
          {props.crumb}
        </button>
      ) : (
        props.crumb && <span className="pane-crumb label">{props.crumb}</span>
      )}
      <HeaderTitle title={props.title} onRename={props.onRename} />
      {props.backgroundTasks === true && <BackgroundMark />}
      {props.desk === undefined && <HarnessBadge harness={props.harness ?? null} />}
      {props.desk && !props.desk.fresh && (
        <DeskHeaderTools
          conversationId={props.desk.conversationId}
          workspace={props.desk.workspace}
          onOpenSession={() => props.panel?.openSession()}
        />
      )}
      <HeaderActions
        onFind={props.onFind}
        onSearchProject={props.onSearchProject}
        onShare={props.onShare}
      >
        {props.children}
      </HeaderActions>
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
