import { useId, useRef, useState, type FormEvent, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import { AttachmentStrip } from "../attachments/attachment-strip.tsx";
import { ImagesNote } from "../attachments/images-note.tsx";
import { useAttachmentIntake } from "../attachments/use-attachment-intake.ts";
import { useStagedTiles } from "../attachments/use-staged-tiles.ts";
import type { AgentControls } from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { firstFailure, useChatControls } from "../controls/use-chat-controls.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { ChatGroupContext } from "../chat-group/chat-group-context.tsx";
import { ChatGroupStrip } from "../chat-group/chat-group-strip.tsx";
import { useChatGroup } from "../chat-group/use-chat-group.ts";
import { DictationMic } from "../dictation/dictation-mic.tsx";
import { HandoffChip } from "../handoff/handoff-chip.tsx";
import { useComposerHandoff } from "../handoff/use-composer-handoff.ts";
import { openModelPicker } from "../models/model-picker.tsx";
import { useChatModel } from "../models/use-chat-model.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import { SteerNotice } from "../steer/steer-notice.tsx";
import { useActiveRunId } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { ComposerBar } from "./composer-bar.tsx";
import { ComposerContext } from "./composer-context.tsx";
import { focusOnChrome } from "./composer-focus.ts";
import { offersQuickReply } from "./composer-quick-replied.ts";
import { ComposerQuick } from "./composer-quick.tsx";
import { ReplyCommentTray } from "./reply-comment-tray.tsx";
import { composerKeyDown } from "./composer-keydown.ts";
import { usePromptHistory } from "./history/use-prompt-history.ts";
import { ComposerMenuPopover } from "./menu/composer-menu-popover.tsx";
import { useComposerMenu } from "./menu/use-composer-menu.ts";
import { useComposerStash } from "./stash/use-composer-stash.ts";
import { useComposerSubmit } from "./use-composer-submit.ts";
import { useComposerText } from "./use-composer-text.ts";
import "../styles/composer-menu.css";

export function Composer(props: {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
  /* null: the chat list has not loaded */
  defaultModel: string | null;
  controls: AgentControls | null;
  workspace: ChatWorkspace;
}): ReactElement {
  const { connection } = useSyncSnapshot();
  const activeRunId = useActiveRunId(props.store);
  const desktop = useDrawerScope() === null;
  const inputId = useId();
  const form = useRef<HTMLFormElement>(null);
  const draft = useComposerText(props.conversationId);
  const { text, input, handlers } = draft;
  const chat = useChatModel(props.conversationId, props.defaultModel);
  const controls = useChatControls(props.conversationId, props.controls);
  const history = usePromptHistory(props.store, draft);
  const stash = useComposerStash(draft, props.conversationId);
  const tiles = useStagedTiles(props.conversationId);
  const intake = useAttachmentIntake(props.conversationId, input);
  const [imagesAsFiles, setImagesAsFiles] = useState(false);
  const chatGroup = useChatGroup({
    store: props.store,
    conversationId: props.conversationId,
    harness: props.harness,
    chat,
    controls,
    summary: props.workspace.summary,
  });
  const handoff = useComposerHandoff(props.store, props.workspace.summary);
  const submit = useComposerSubmit({
    store: props.store,
    blocked: handoff.refusal,
    harness: props.harness,
    draft,
    model: chat.send,
    imagesAsFiles,
    chatGroup: chatGroup.sender,
  });
  const menu = useComposerMenu({
    draft,
    conversationId: props.conversationId,
    folder: `${props.workspace.summary?.project_id}:${props.workspace.summary?.worktree_id}`,
    offline: connection === "offline",
    runMarkhor: (id) => (id === "model" ? openModelPicker() : stash.show()),
  });
  const { bindings } = useShortcutBindings();
  const settingError = firstFailure([chat, controls.effort, controls.mode, controls.plan]);
  const shownError = submit.error ?? settingError ?? handoff.agent.failure;
  const onKeyDown = composerKeyDown({
    draft,
    menu,
    history,
    bindings,
    send: submit.submit,
    stash: stash.stashDraft,
    running: desktop && activeRunId !== null,
    stop: submit.stop,
  });

  function send(event: FormEvent): void {
    event.preventDefault();
    submit.submit(false);
  }

  return (
    <ChatGroupContext.Provider value={chatGroup}>
      <ComposerQuick
        store={props.store}
        draft={draft}
        model={chat.send}
        offered={offersQuickReply(props.workspace.summary)}
        blocked={
          handoff.refusal !== null || chatGroup.sender.armed || chatGroup.sender.blocked !== null
        }
      />
      <form
        ref={form}
        className={intake.dragging ? "composer composer-dropping" : "composer"}
        data-testid="composer"
        onSubmit={send}
        onMouseDown={(event) => focusOnChrome(event, input)}
        {...intake.drop}
      >
        <HandoffChip chip={handoff.chip} />
        <ComposerContext conversationId={props.conversationId} workspace={props.workspace} />
        <ReplyCommentTray conversationId={props.conversationId} />
        <ChatGroupStrip />
        <AttachmentStrip conversationId={props.conversationId} tiles={tiles} />
        <label htmlFor={inputId} className="visually-hidden">
          Message
        </label>
        <textarea
          ref={input}
          id={inputId}
          className="composer-input"
          autoCorrect="off"
          autoCapitalize="off"
          spellCheck={false}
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
          onPaste={intake.onPaste}
          onKeyDown={(event) => {
            intake.onKeyDown(event);
            onKeyDown(event);
          }}
        />
        {!desktop && <DictationMic draft={draft} conversationId={props.conversationId} />}
        {menu.visible && <ComposerMenuPopover menu={menu} anchor={form} />}
        <ImagesNote tiles={tiles} asFiles={imagesAsFiles} onAsFiles={setImagesAsFiles} />
        <SteerNotice
          state={submit.steer.state}
          onSendAsNew={submit.sendAsNew}
          onDismiss={submit.steer.clear}
        />
        {shownError !== null && (
          <p role="alert" className="message-error composer-error">
            {shownError}
          </p>
        )}
        <p role="status" className="composer-notice">
          {stash.stash.notice ?? intake.notice ?? submit.waiting}
        </p>
        <ComposerBar
          store={props.store}
          conversationId={props.conversationId}
          harness={props.harness}
          defaultModel={props.defaultModel}
          workspace={props.workspace}
          chat={chat}
          controls={controls}
          draft={draft}
          history={history}
          stash={stash}
          submit={submit}
          handoff={handoff}
          running={activeRunId !== null}
          onFiles={intake.add}
          onNotice={intake.notify}
        />
      </form>
    </ChatGroupContext.Provider>
  );
}
