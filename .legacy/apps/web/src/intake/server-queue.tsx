import { useQuery } from "@tanstack/react-query";
import type { IntakeClient } from "./intake-types";
import type { PendingRecord } from "./pending-store";
import { queueRows } from "./queue-rows";
import { queueKey } from "./use-intake";

function clock(ms: number): string {
  return new Date(ms).toLocaleTimeString([], {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

/**
 * Server-authoritative queue. A failed refresh keeps the last server data on
 * screen and says it may be stale; it never turns into an empty queue.
 */
export function ServerQueue({
  client,
  records,
  environmentId,
}: {
  client: IntakeClient;
  records: PendingRecord[];
  /** Environment identified at connect; a different queue environment is flagged. */
  environmentId: string;
}) {
  const query = useQuery({
    queryKey: queueKey(client.targetKey, environmentId),
    queryFn: ({ signal }) => client.queue(signal),
    refetchInterval: 5_000,
    retry: false,
  });

  let status: string;
  let tone = "";
  if (query.isPending) {
    status = "Loading the server queue…";
  } else if (query.isError && !query.data) {
    status = `Could not reach the server: ${query.error.message}`;
    tone = "problem";
  } else if (query.isError) {
    status = `Server unreachable · showing the queue as of ${clock(query.dataUpdatedAt)}`;
    tone = "unknown";
  } else if (query.data && query.data.environment_id !== environmentId) {
    status = `The server is now environment ${query.data.environment_id}, not ${environmentId}. Reconnect before sending; earlier messages stay unconfirmed for their own environment.`;
    tone = "problem";
  } else {
    status = `Reachable · updated ${clock(query.dataUpdatedAt)}`;
  }

  const rows = query.data ? queueRows(query.data, records) : [];
  return (
    <section className="intake-section" aria-labelledby="intake-queue-heading">
      <div className="intake-section-head">
        <h2 id="intake-queue-heading">Server queue</h2>
        <button type="button" onClick={() => void query.refetch()} disabled={query.isFetching}>
          Refresh
        </button>
      </div>
      <p className={`intake-state ${tone}`} role="status">
        {status}
      </p>
      <p className="intake-muted">
        Order and positions come from the server. Queued means stored and waiting; no runner is
        connected in this build, so nothing here is running or completed.
      </p>
      {query.data && rows.length === 0 && <p className="intake-muted">Nothing is queued yet.</p>}
      {rows.length > 0 && (
        <ol className="intake-list" aria-label="Queued messages in server order">
          {rows.map((row) => (
            <li className="intake-item intake-row" key={row.commandId}>
              <span className="intake-position">#{row.position}</span>
              <span className="intake-text">
                {row.text ?? <em className="intake-muted">Sent from another device</em>}
              </span>
              <span className="intake-state stored">Queued</span>
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
