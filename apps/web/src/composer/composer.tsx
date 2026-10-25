import {
  useEffect,
  useId,
  useRef,
  useState,
  useSyncExternalStore,
  type FormEvent,
  type KeyboardEvent,
  type MouseEvent,
  type ReactElement,
} from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import { ContextIndicator } from "../context/context-indicator.tsx";
import type { AgentControls } from "../contract/agent-controls-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { ComposerControls } from "../controls/composer-controls.tsx";
import { firstFailure, useChatControls } from "../controls/use-chat-controls.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { useChatModel } from "../models/use-chat-model.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { useActiveRunId } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { readDraft, writeDraft } from "./composer-draft.ts";
import { registerInserter, withSnippet } from "./composer-insert.ts";
import { ComposerContext } from "./composer-context.tsx";
import { sendChatMessage } from "./composer-send.ts";

type SendError = { kind: "none" } | { kind: "failed"; message: string };

export function Composer(props: {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
  /* null: the chat list has not loaded */
  defaultModel: string | null;
  controls: AgentControls | null;
  workspace: ChatWorkspace;
}): ReactElement {
  const session = useAppSession();
  const { environment } = useSyncSnapshot();
  const activeRunId = useActiveRunId(props.store);
  const inputId = useId();
  const input = useRef<HTMLTextAreaElement>(null);
  const [text, setText] = useState(() => readDraft(props.conversationId));
  const [error, setError] = useState<SendError>({ kind: "none" });
  const chat = useChatModel(props.conversationId, props.defaultModel);
  const controls = useChatControls(props.conversationId, props.controls);
  const lastRun = useSyncExternalStore(props.store.blocks.subscribeAny, props.store.runClock.model);
  const settingError = firstFailure([chat, controls.effort, controls.mode, controls.plan]);
  const shownError = error.kind === "failed" ? error.message : settingError;
  const canSend = text.trim() !== "" && environment !== null;

  function update(next: string): void {
    setText(next);
    writeDraft(props.conversationId, next);
  }

  useEffect(
    () =>
      registerInserter(props.conversationId, (snippet) => {
        setText((current) => {
          const next = withSnippet(current, snippet);

          writeDraft(props.conversationId, next);
          return next;
        });
        /* after a closing dialog restores focus */
        requestAnimationFrame(() => input.current?.focus());
      }),
    [props.conversationId],
  );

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

  /* a click on the box's chrome focuses the text */
  function focusInput(event: MouseEvent<HTMLFormElement>): void {
    const target = event.target instanceof Element ? event.target : null;

    if (
      target &&
      !target.closest("button, a, input, textarea, select, label, [role], [tabindex]")
    ) {
      event.preventDefault();
      input.current?.focus();
    }
  }

  function stop(): void {
    if (activeRunId && environment) {
      session.outbox.interrupt(props.conversationId, activeRunId, environment.environment_id);
    }
  }

  return (
    <form className="composer" onSubmit={send} onMouseDown={focusInput}>
      <ComposerContext conversationId={props.conversationId} workspace={props.workspace} />
      <label htmlFor={inputId} className="visually-hidden">
        Message
      </label>
      <textarea
        ref={input}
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
      {shownError !== null && (
        <p role="alert" className="message-error composer-error">
          {shownError}
        </p>
      )}
      <div className="composer-bar">
        {props.harness !== null && props.defaultModel !== null ? (
          <ComposerControls
            harness={props.harness}
            chat={chat}
            controls={controls}
            lastRun={lastRun}
          />
        ) : (
          <span className="composer-controls">{props.harness && HARNESS_LABEL[props.harness]}</span>
        )}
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
