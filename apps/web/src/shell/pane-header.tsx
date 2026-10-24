import type { ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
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

export function PaneHeader(props: {
  title: string;
  harness?: Harness | null;
  onOpenDrawer: (() => void) | null;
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
      <h1 className="pane-title">{props.title}</h1>
      <HarnessBadge harness={props.harness ?? null} />
      <ConnectionIndicator />
    </header>
  );
}
