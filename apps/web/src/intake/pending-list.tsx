import type { PendingRecord } from "./pending-store";
import type { Activity } from "./use-intake";

type Actions = {
  onRetry: (record: PendingRecord) => void;
  onCheck: (record: PendingRecord) => void;
  onDismiss: (record: PendingRecord) => void;
  onReuseText: (text: string) => void;
};

function describe(
  record: PendingRecord,
  activity: Activity | undefined,
  otherEnvironment: boolean,
): { label: string; tone: string } {
  if (activity === "sending") return { label: "Sending…", tone: "busy" };
  if (activity === "checking") return { label: "Checking with server…", tone: "busy" };
  switch (record.state) {
    case "accepted":
      return {
        label: `Stored · queue position ${record.receipt?.queue_position ?? "?"} · not run yet`,
        tone: "stored",
      };
    case "conflict":
      return { label: "ID conflict · not resent", tone: "problem" };
    case "unconfirmed":
      if (otherEnvironment) {
        return { label: "Belongs to another server environment · not sent here", tone: "unknown" };
      }
      return record.attempts.length === 0
        ? { label: "Saved here · not sent yet", tone: "unknown" }
        : { label: "Not confirmed · may or may not be stored", tone: "unknown" };
  }
}

export function PendingList({
  records,
  unreadable,
  environmentId,
  activity,
  ...actions
}: {
  records: PendingRecord[];
  /** Stored command IDs whose record could not be read; never hidden. */
  unreadable: string[];
  environmentId: string | null;
  activity: ReadonlyMap<string, Activity>;
} & Actions) {
  const visible = records.toReversed();
  return (
    <section className="intake-section" aria-labelledby="intake-sent-heading">
      <h2 id="intake-sent-heading">Sent from this browser</h2>
      {unreadable.length > 0 && (
        <div className="intake-card intake-problem" role="alert">
          <span>
            {unreadable.length} saved message record(s) in this browser could not be read (damaged
            or from an older version). They were left untouched and may still be unconfirmed on the
            server: {unreadable.join(", ")}
          </span>
        </div>
      )}
      {visible.length === 0 && unreadable.length === 0 ? (
        <p className="intake-muted">Nothing sent from this browser for this conversation yet.</p>
      ) : (
        <ul className="intake-list">
          {visible.map((record) => (
            <PendingItem
              key={record.commandId}
              record={record}
              verified={environmentId !== null}
              otherEnvironment={environmentId !== null && record.environmentId !== environmentId}
              activity={activity.get(record.commandId)}
              {...actions}
            />
          ))}
        </ul>
      )}
    </section>
  );
}

function PendingItem({
  record,
  verified,
  otherEnvironment,
  activity,
  onRetry,
  onCheck,
  onDismiss,
  onReuseText,
}: {
  record: PendingRecord;
  /** The server environment is verified for this connection; required to act. */
  verified: boolean;
  otherEnvironment: boolean;
  activity: Activity | undefined;
} & Actions) {
  const { label, tone } = describe(record, activity, otherEnvironment);
  const busy = activity !== undefined;
  const unconfirmed = record.state === "unconfirmed";
  const sendable = unconfirmed && verified && !otherEnvironment;
  return (
    <li className="intake-item">
      <p className="intake-text">{record.text}</p>
      <p className={`intake-state ${tone}`} role="status">
        {label}
      </p>
      {record.problem && !busy && <p className="intake-muted">{record.problem}</p>}
      {record.state === "accepted" && record.receipt && (
        <p className="intake-muted">
          Receipt {record.receipt.accepted_at} · from {record.receipt.origin_device} · model{" "}
          {record.receipt.snapshot.model}
        </p>
      )}
      <div className="intake-actions">
        <span className="intake-id" title={`Environment ${record.environmentId}`}>
          {record.commandId}
        </span>
        {unconfirmed && !verified && (
          <span className="intake-muted">Connect to check or retry</span>
        )}
        {sendable && (
          <>
            {record.attempts.length > 0 && (
              <button type="button" disabled={busy} onClick={() => onCheck(record)}>
                Check server
              </button>
            )}
            <button type="button" disabled={busy} onClick={() => onRetry(record)}>
              {record.attempts.length === 0 ? "Send" : "Retry same message"}
            </button>
          </>
        )}
        {(record.state === "conflict" || otherEnvironment || record.attempts.length > 0) && (
          <button type="button" onClick={() => onReuseText(record.text)}>
            Copy to new draft
          </button>
        )}
        {record.state !== "unconfirmed" && (
          <button type="button" onClick={() => onDismiss(record)}>
            Hide
          </button>
        )}
      </div>
    </li>
  );
}
