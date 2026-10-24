import { useEffect, useRef, useState, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import { TitleEditor } from "../conversations/title-editor.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { HarnessBadge } from "../harness/harness-badge.tsx";
import type { SyncConnection } from "../sync/sync-session.ts";

const CONNECTION_LABEL: Record<SyncConnection, string> = {
  connecting: "Connecting",
  connected: "Connected",
  reconnecting: "Reconnecting",
  offline: "Offline",
};

function ConnectionIndicator(): ReactElement {
  const { connection } = useSyncSnapshot();

  return (
    <span
      className={`connection connection-${connection}`}
      data-connection={connection}
      role="status"
      aria-live="polite"
    >
      <span className="connection-dot" aria-hidden="true" />
      {CONNECTION_LABEL[connection]}
    </span>
  );
}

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

export function PaneHeader(props: {
  title: string;
  harness?: Harness | null;
  onOpenDrawer: (() => void) | null;
  onRename?: (title: string) => Promise<string | null>;
}): ReactElement {
  return (
    <header className="pane-header">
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
      <HeaderTitle title={props.title} onRename={props.onRename} />
      <HarnessBadge harness={props.harness ?? null} />
      <ConnectionIndicator />
    </header>
  );
}
