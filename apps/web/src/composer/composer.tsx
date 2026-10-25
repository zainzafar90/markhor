import {
  useId,
  useRef,
  useState,
  useSyncExternalStore,
  type FormEvent,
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
import { openModelPicker } from "../models/model-picker.tsx";
import { useChatModel } from "../models/use-chat-model.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { useActiveRunId } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { composerKeyDown } from "./composer-keydown.ts";
import { ComposerContext } from "./composer-context.tsx";
import { sendChatMessage } from "./composer-send.ts";
import { RecallButton } from "./history/recall-button.tsx";
import { usePromptHistory } from "./history/use-prompt-history.ts";
import { ComposerMenuPopover } from "./menu/composer-menu-popover.tsx";
import { useComposerMenu } from "./menu/use-composer-menu.ts";
import { StashMenu } from "./stash/stash-menu.tsx";
import { useComposerStash } from "./stash/use-composer-stash.ts";
import { useComposerText } from "./use-composer-text.ts";
import "../styles/composer-menu.css";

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
  const { environment, connection } = useSyncSnapshot();
  const activeRunId = useActiveRunId(props.store);
  const inputId = useId();
  const form = useRef<HTMLFormElement>(null);
  const draft = useComposerText(props.conversationId);
  const { text, input, handlers } = draft;
  const [error, setError] = useState<SendError>({ kind: "none" });
  const chat = useChatModel(props.conversationId, props.defaultModel);
  const controls = useChatControls(props.conversationId, props.controls);
  const lastRun = useSyncExternalStore(props.store.blocks.subscribeAny, props.store.runClock.model);
  const history = usePromptHistory(props.store, text);
  const stash = useComposerStash(draft, props.conversationId);
  const menu = useComposerMenu({
    draft,
    conversationId: props.conversationId,
    folder: `${props.workspace.summary?.project_id}:${props.workspace.summary?.worktree_id}`,
    offline: connection === "offline",
    runZenro: (id) => (id === "model" ? openModelPicker() : stash.show()),
  });
  const settingError = firstFailure([chat, controls.effort, controls.mode, controls.plan]);
  const shownError = error.kind === "failed" ? error.message : settingError;
  const canSend = text.trim() !== "" && environment !== null;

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

    draft.set("");
    setError({ kind: "none" });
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
    <form ref={form} className="composer" onSubmit={send} onMouseDown={focusInput}>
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
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={menu.open}
        aria-controls={menu.open ? menu.listId : undefined}
        aria-activedescendant={menu.open ? menu.optionId(menu.active) : undefined}
        onChange={handlers.onChange}
        onSelect={handlers.onSelect}
        onFocus={handlers.onFocus}
        onBlur={handlers.onBlur}
        onCompositionStart={handlers.onCompositionStart}
        onCompositionEnd={handlers.onCompositionEnd}
        onKeyDown={composerKeyDown({ draft, menu, history, send, stash: stash.stashDraft })}
      />
      {menu.visible && <ComposerMenuPopover menu={menu} anchor={form} />}
      {shownError !== null && (
        <p role="alert" className="message-error composer-error">
          {shownError}
        </p>
      )}
      <p role="status" className="composer-notice">
        {stash.stash.notice}
      </p>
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
        <StashMenu
          stash={stash.stash}
          draft={text}
          open={stash.open}
          onOpen={stash.setOpen}
          onSave={stash.save}
          onRestore={stash.restore}
        />
        <RecallButton draft={draft} history={history} />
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
