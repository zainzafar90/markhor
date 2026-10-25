import { useId, useState, type FormEvent, type KeyboardEvent, type ReactElement } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import { ContextIndicator } from "../context/context-indicator.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { useChatModel } from "../models/use-chat-model.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { useActiveRunId } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { readDraft, writeDraft } from "./composer-draft.ts";
import { ComposerContext } from "./composer-context.tsx";
import { sendChatMessage } from "./composer-send.ts";

type SendError = { kind: "none" } | { kind: "failed"; message: string };

export function Composer(props: {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
  /* null: the chat list has not loaded */
  defaultModel: string | null;
  workspace: ChatWorkspace;
}): ReactElement {
  const session = useAppSession();
  const { environment } = useSyncSnapshot();
  const activeRunId = useActiveRunId(props.store);
  const inputId = useId();
  const [text, setText] = useState(() => readDraft(props.conversationId));
  const [error, setError] = useState<SendError>({ kind: "none" });
  const chat = useChatModel(props.conversationId, props.defaultModel);
  const modelError = chat.change.kind === "failed" ? chat.change.message : null;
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

    const result = sendChatMessage(session, props.store, text, chat.send);

    if (result.kind === "failed") {
      setError(result);
      return;
    }

    update("");
    setError({ kind: "none" });
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void {
    if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
      event.preventDefault();
      send();
    }
  }

  function stop(): void {
    if (activeRunId && environment) {
      session.outbox.interrupt(props.conversationId, activeRunId, environment.environment_id);
    }
  }

  return (
    <form className="composer" onSubmit={send}>
      <ComposerContext
        store={props.store}
        conversationId={props.conversationId}
        harness={props.harness}
        workspace={props.workspace}
        chat={props.defaultModel === null ? null : chat}
      />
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
          {error.kind === "failed" || modelError !== null ? (
            <span role="alert" className="message-error">
              {error.kind === "failed" ? error.message : modelError}
            </span>
          ) : (
            "Enter to send · Shift+Enter for a new line"
          )}
        </span>
        <ContextIndicator
          conversationId={props.conversationId}
          listed={props.workspace.summary !== null}
        />
        {activeRunId && (
          <button type="button" className="button" onClick={stop}>
            Stop
          </button>
        )}
        <button type="submit" className="button primary" disabled={!canSend}>
          Send
          <kbd className="kbd" aria-hidden="true">
            ↵
          </kbd>
        </button>
      </div>
    </form>
  );
}
