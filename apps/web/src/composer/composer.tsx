import { useId, useState, type FormEvent, type KeyboardEvent, type ReactElement } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { useActiveRunId } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { readDraft, writeDraft } from "./composer-draft.ts";

type SendError = { kind: "none" } | { kind: "failed"; message: string };

/* sends must show, so leave older windows */
function showLatest(store: TranscriptStore): void {
  const phase = store.phase();

  if (phase.kind === "ready" && phase.window === "history") {
    void store.load();
  }
}

export function Composer(props: {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
}): ReactElement {
  const { outbox } = useAppSession();
  const { environment } = useSyncSnapshot();
  const activeRunId = useActiveRunId(props.store);
  const inputId = useId();
  const [text, setText] = useState(() => readDraft(props.conversationId));
  const [error, setError] = useState<SendError>({ kind: "none" });
  const canSend = text.trim() !== "" && environment !== null;

  function update(next: string): void {
    setText(next);
    writeDraft(props.conversationId, next);
  }

  function send(event?: FormEvent): void {
    event?.preventDefault();

    if (!canSend) {
      return;
    }

    try {
      outbox.send(props.conversationId, text, environment.environment_id);
      showLatest(props.store);
      update("");
      setError({ kind: "none" });
    } catch (failure) {
      console.error("zenro: could not save the send before posting", failure);
      setError({
        kind: "failed",
        message: "Not sent: this browser could not save the message first.",
      });
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void {
    if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
      event.preventDefault();
      send();
    }
  }

  function stop(): void {
    if (activeRunId && environment) {
      outbox.interrupt(props.conversationId, activeRunId, environment.environment_id);
    }
  }

  return (
    <form className="composer" onSubmit={send}>
      <label htmlFor={inputId} className="visually-hidden">
        Message
      </label>
      <textarea
        id={inputId}
        className="composer-input"
        rows={1}
        placeholder={
          activeRunId
            ? "Queue a follow-up…"
            : `Message ${props.harness ? HARNESS_LABEL[props.harness] : "the agent"}…`
        }
        value={text}
        onChange={(event) => update(event.target.value)}
        onKeyDown={onKeyDown}
      />
      <div className="composer-bar">
        <span className="composer-hint">
          {error.kind === "failed" ? (
            <span role="alert" className="message-error">
              {error.message}
            </span>
          ) : (
            "Enter to send · Shift+Enter for a new line"
          )}
        </span>
        {activeRunId && (
          <button type="button" className="button" onClick={stop}>
            Stop
          </button>
        )}
        <button type="submit" className="button primary" disabled={!canSend}>
          Send
        </button>
      </div>
    </form>
  );
}
