import { useEffect, useState, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import type { SyncConnection } from "../sync/sync-session.ts";
import { retryCountdownText } from "./connection-retry.ts";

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

/* mounted only while the link is down */
function RetryText(props: { retryAt: number | null }): ReactElement {
  const [now, setNow] = useState<number | null>(null);

  useEffect(() => {
    const first = setTimeout(() => setNow(Date.now()), 0);
    const timer = setInterval(() => setNow(Date.now()), 500);

    return () => {
      clearTimeout(first);
      clearInterval(timer);
    };
  }, []);

  const text = now === null ? null : retryCountdownText(props.retryAt, now);

  return <>{text ?? "Reconnecting."}</>;
}

export function ConnectionNotice(): ReactElement {
  const { connection, retryAt } = useSyncSnapshot();
  const lost = connection === "reconnecting" || connection === "offline";

  return (
    <div className="connection-notice-slot" role="status" aria-live="polite">
      {lost && (
        <p className="connection-notice">
          <span className="connection-dot" aria-hidden="true" />
          <span>
            {connection === "offline" ? "Offline. " : ""}
            <RetryText retryAt={retryAt} /> Chats catch up when the server is back.
          </span>
        </p>
      )}
    </div>
  );
}
