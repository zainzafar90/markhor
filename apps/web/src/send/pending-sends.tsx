import { useEffect, useState, type ReactElement } from "react";

import { useAppSession, useOutboxEntries, useSyncSnapshot } from "../app/app-context.tsx";
import { userBlockId } from "../contract/block-contract.ts";
import { useHasBlock } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { StatusChip } from "../transcript/user-message.tsx";
import { isVisibleSend, type PendingSend, type SendState } from "./send-entry.ts";

function useSecondsUntil(at: number): number {
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 1_000);
    return () => window.clearInterval(timer);
  }, []);

  return Math.max(0, Math.ceil((at - now) / 1_000));
}

function RetryChip(props: { state: Extract<SendState, { kind: "unconfirmed" }> }): ReactElement {
  const seconds = useSecondsUntil(props.state.retryAt);
  const what = props.state.rateLimited ? "Rate limited" : "Not confirmed";

  return <StatusChip tone="unconfirmed" label={`${what} · retrying in ${seconds}s`} />;
}

function stateChip(state: SendState): ReactElement {
  switch (state.kind) {
    case "sending": {
      return <StatusChip tone="sending" label={state.attempt === 0 ? "Sending…" : "Retrying…"} />;
    }
    case "unconfirmed": {
      return <RetryChip state={state} />;
    }
    case "accepted": {
      return <StatusChip tone="queued" label="Queued" />;
    }
    case "rejected": {
      return <StatusChip tone="failed" label={`Not sent · ${state.message}`} />;
    }
    case "blocked": {
      const label =
        state.code === "unauthorized"
          ? "Waiting for a valid token"
          : "Different backend · not sent";
      return <StatusChip tone="failed" label={label} />;
    }
  }
}

function PendingSendRow(props: {
  store: TranscriptStore;
  entry: PendingSend;
}): ReactElement | null {
  const { outbox } = useAppSession();
  const { environment } = useSyncSnapshot();
  const { entry } = props;
  const landed = useHasBlock(props.store, userBlockId(entry.command.command_id));
  const stopped =
    entry.state.kind === "rejected" ||
    (entry.state.kind === "blocked" && entry.state.code === "environment_mismatch");

  if (landed) {
    return null;
  }

  return (
    <article className="user-message pending-send" aria-label="You, not yet confirmed">
      <div className="user-bubble">{entry.command.text}</div>
      <div className="message-meta">{stateChip(entry.state)}</div>
      {stopped && (
        <div className="message-actions">
          {environment && (
            <button
              type="button"
              className="button small"
              onClick={() => outbox.sendAgain(entry.command.command_id, environment.environment_id)}
            >
              Send again as new message
            </button>
          )}
          <button
            type="button"
            className="button small quiet"
            onClick={() => outbox.discard(entry.command.command_id)}
          >
            Dismiss
          </button>
        </div>
      )}
    </article>
  );
}

export function PendingSends(props: { store: TranscriptStore }): ReactElement {
  const entries = useOutboxEntries().filter(
    (entry): entry is PendingSend =>
      isVisibleSend(entry) && entry.conversationId === props.store.conversationId,
  );

  return (
    <div className="pending-sends" aria-live="polite">
      {entries.map((entry) => (
        <PendingSendRow key={entry.command.command_id} store={props.store} entry={entry} />
      ))}
    </div>
  );
}
