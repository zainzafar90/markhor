import type { ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import { UNPLUGGED } from "../art/state-art.tsx";
import type { SyncConnection } from "../sync/sync-session.ts";

const CONNECTION_LABEL: Record<SyncConnection, string> = {
  connecting: "Connecting",
  connected: "Connected",
  reconnecting: "Reconnecting",
  offline: "Offline",
};

/* the bench waits on data-connection */
export function ConnectionDot(): ReactElement {
  const { connection } = useSyncSnapshot();

  return (
    <span
      className={`connection connection-${connection}`}
      data-connection={connection}
      title={CONNECTION_LABEL[connection]}
    >
      <span className="connection-dot" aria-hidden="true" />
      <span className="visually-hidden">{CONNECTION_LABEL[connection]}</span>
    </span>
  );
}

/* no retry time exposed, so no countdown */
export function ConnectionNotice(): ReactElement {
  const { connection } = useSyncSnapshot();
  const lost = connection === "reconnecting" || connection === "offline";

  return (
    <div className="connection-notice-slot" role="status" aria-live="polite">
      {lost && (
        <p className="connection-notice">
          <span className="connection-notice-art" aria-hidden="true">
            {UNPLUGGED}
          </span>
          <span>
            {connection === "offline" ? "Offline. " : ""}Reconnecting… Your chats catch up when the
            server is back.
          </span>
        </p>
      )}
    </div>
  );
}
