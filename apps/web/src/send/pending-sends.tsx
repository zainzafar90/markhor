import { useEffect, useState, type ReactElement } from "react";

import { useAppSession, useOutboxEntries, useSyncSnapshot } from "../app/app-context.tsx";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import { userBlockId } from "../contract/run/block-ids.ts";
import { useHasBlock } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { StatusChip } from "../transcript/message/user-message.tsx";
import { isVisibleSend, sendNeedsEdit, type PendingSend, type SendState } from "./send-entry.ts";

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

/* sending and queued: the status line says it */
function stateChip(state: SendState): ReactElement | null {
  switch (state.kind) {
    case "uploading": {
      return <StatusChip tone="sending" label="Waiting to upload" />;
    }
    case "upload_lost": {
      return <StatusChip tone="failed" label="Upload lost, re-add the files" />;
    }
    case "sending": {
      return state.attempt === 0 ? null : <StatusChip tone="sending" label="Retrying…" />;
    }
    case "unconfirmed": {
      return <RetryChip state={state} />;
    }
    case "accepted": {
      return null;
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

/* the text goes back to the composer */
function EditInComposerActions(props: { entry: PendingSend }): ReactElement {
  const { outbox } = useAppSession();
  const { entry } = props;

  return (
    <div className="message-actions">
      <button
        type="button"
        className="button small"
        onClick={() => {
          insertIntoComposer(entry.conversationId, entry.command.text);
          outbox.discard(entry.command.command_id);
        }}
      >
        Edit in composer
      </button>
      <button
        type="button"
        className="button small quiet"
        onClick={() => outbox.discard(entry.command.command_id)}
      >
        Dismiss
      </button>
    </div>
  );
}

function PendingSendRow(props: {
  store: TranscriptStore;
  entry: PendingSend;
}): ReactElement | null {
  const { outbox } = useAppSession();
  const { environment } = useSyncSnapshot();
  const { entry } = props;
  const landed = useHasBlock(props.store, userBlockId(entry.command.command_id));
  const edit = entry.state.kind === "upload_lost" || sendNeedsEdit(entry.state);
  const stopped =
    !edit &&
    (entry.state.kind === "rejected" ||
      (entry.state.kind === "blocked" && entry.state.code === "environment_mismatch"));
  const files = entry.command.attachments?.length ?? 0;
  const [failure, setFailure] = useState<string | null>(null);

  function sendAgain(environmentId: string): void {
    const result = outbox.sendAgain(entry.command.command_id, environmentId);

    setFailure(result.kind === "failed" ? result.message : null);
  }

  if (landed) {
    return null;
  }

  return (
    <article className="user-message pending-send" aria-label="You, not yet confirmed">
      {entry.command.text !== "" && <div className="user-bubble">{entry.command.text}</div>}
      <div className="message-meta">
        {stateChip(entry.state)}
        {files > 0 && <span className="muted">{files === 1 ? "1 file" : `${files} files`}</span>}
      </div>
      {failure !== null && (
        <p className="message-error" role="alert">
          {failure}
        </p>
      )}
      {edit && <EditInComposerActions entry={entry} />}
      {stopped && (
        <div className="message-actions">
          {environment && (
            <button
              type="button"
              className="button small"
              onClick={() => sendAgain(environment.environment_id)}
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
