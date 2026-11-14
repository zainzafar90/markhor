import { useId, useRef, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import { acpAgentOf } from "../steer/steer-gate.ts";
import { AttachmentStrip } from "../attachments/attachment-strip.tsx";
import { useImagesAsFiles } from "../attachments/images-choice/images-as-files-choice.ts";
import { ImagesNote } from "../attachments/images-note.tsx";
import { useAttachmentIntake } from "../attachments/use-attachment-intake.ts";
import { useStagedTiles } from "../attachments/use-staged-tiles.ts";
import type { AgentControls } from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { AGENT_SUPPORT } from "../controls/agent-controls.ts";
import { firstFailure, useChatControls } from "../controls/use-chat-controls.ts";
import { ChatGroupContext } from "../chat-group/chat-group-context.tsx";
import { ChatGroupStrip } from "../chat-group/chat-group-strip.tsx";
import { useChatGroup } from "../chat-group/use-chat-group.ts";
import { DictationMic } from "../dictation/offer/dictation-slot.tsx";
import { HandoffChip } from "../handoff/handoff-chip.tsx";
import { useComposerHandoff } from "../handoff/use-composer-handoff.ts";
import { openModelPicker } from "../models/model-picker.tsx";
import { useChatModel } from "../models/use-chat-model.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import { useActiveRunId } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { usePendingApprovals } from "../approvals/use-decline-before-send.ts";
import { NextStepBox } from "../agent-show/next-step/next-step-box.tsx";
import { ComposerBar } from "./composer-bar.tsx";
import { ComposerInput } from "./composer-input.tsx";
import { ComposerContext } from "./composer-context.tsx";
import { focusOnChrome } from "./composer-focus.ts";
import { offersQuickReply } from "./composer-quick-replied.ts";
import { ComposerQuick } from "./composer-quick.tsx";
import { ReplyCommentTray } from "./reply-comment-tray.tsx";
import { useComposerKeyDown } from "./keys/use-composer-keydown.ts";
import { listEnter } from "./list/composer-list-keys.ts";
import { usePasteToFocus } from "./paste/composer-paste-focus.ts";
import { useComposerPlaceholder } from "./keys/use-composer-placeholder.ts";
import { usePromptHistory } from "./history/use-prompt-history.ts";
import { useMentionDrop } from "./mention/use-mention-drop.ts";
import { AgentPreflightNotice } from "./preflight/agent-preflight-notice.tsx";
import { ComposerNotices, WaitNotice } from "./notices/composer-notices.tsx";
import { ComposerMenuPopover } from "./menu/composer-menu-popover.tsx";
import { useComposerMenu } from "./menu/use-composer-menu.ts";
import { markhorRunner } from "./slash/markhor-command.ts";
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
  const { connection, environment } = useSyncSnapshot();
  const activeRunId = useActiveRunId(props.store);
  const pending = usePendingApprovals(props.store);
  const desktop = useDrawerScope() === null;
  const placeholder = useComposerPlaceholder({
    declining: pending.length > 0,
    running: activeRunId !== null,
    harness: props.harness,
  });
  const inputId = useId();
  const form = useRef<HTMLFormElement>(null);
  const draft = useComposerText(props.conversationId);
  const { input } = draft;
  const chat = useChatModel(props.conversationId, props.defaultModel);
  const controls = useChatControls(props.conversationId, props.controls);
  const history = usePromptHistory(props.store, draft);
  const stash = useComposerStash(draft, props.conversationId);
  const intake = useAttachmentIntake(props.conversationId, input);
  const drop = useMentionDrop(props.conversationId, intake);
  const tiles = useStagedTiles(props.conversationId);
  const [imagesAsFiles, setImagesAsFiles] = useImagesAsFiles(props.conversationId);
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
    acpAgent: acpAgentOf(props.workspace.summary?.acp_agent, environment?.acp_agents),
    draft,
    model: chat.send,
    imagesAsFiles,
    chatGroup: chatGroup.sender,
  });
  const menu = useComposerMenu({
    draft,
    conversationId: props.conversationId,
    folder: `${props.workspace.summary?.project_id}:${props.workspace.summary?.worktree_id}`,
    projectId: props.workspace.summary?.project_id ?? null,
    offline: connection === "offline",
    runMarkhor: markhorRunner({
      openModel: openModelPicker,
      showStash: stash.show,
      plan: controls.plan,
    }),
    planSupported: props.harness !== null && AGENT_SUPPORT[props.harness].plan,
  });
  usePasteToFocus(input, intake);
  const failure = firstFailure([chat, ...Object.values(controls)]);
  const shownError = submit.error ?? failure ?? handoff.agent.failure;
  const onKeyDown = useComposerKeyDown({
    draft,
    menu,
    history,
    send: submit.submit,
    stash: stash.stashDraft,
    running: desktop && activeRunId !== null,
    stop: submit.stop,
  });

  return (
    <ChatGroupContext.Provider value={chatGroup}>
      <NextStepBox
        store={props.store}
        model={chat.send}
        hidden={!offersQuickReply(props.workspace.summary)}
      />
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
        className={drop.dragging ? "composer composer-dropping" : "composer"}
        data-testid="composer"
        onSubmit={(event) => {
          event.preventDefault();
          submit.submit(false);
        }}
        onMouseDown={(event) => focusOnChrome(event, input)}
        {...drop.drop}
      >
        <HandoffChip chip={handoff.chip} />
        <ComposerContext conversationId={props.conversationId} workspace={props.workspace} />
        <ReplyCommentTray conversationId={props.conversationId} />
        <ChatGroupStrip />
        <AttachmentStrip conversationId={props.conversationId} tiles={tiles} />
        <WaitNotice waiting={submit.waiting} status={stash.stash.notice ?? intake.notice} />
        <label htmlFor={inputId} className="visually-hidden">
          Message
        </label>
        <ComposerInput
          id={inputId}
          inputRef={input}
          draft={draft}
          menu={menu}
          placeholder={placeholder}
          onPaste={intake.onPaste}
          onKeyDown={(event) => {
            intake.onKeyDown(event);
            onKeyDown(event);
            listEnter(event, draft);
          }}
        />
        {!desktop && <DictationMic draft={draft} conversationId={props.conversationId} />}
        {menu.visible && <ComposerMenuPopover menu={menu} anchor={form} />}
        <ImagesNote
          tiles={tiles}
          harness={props.harness}
          summary={props.workspace.summary}
          model={chat.shown}
          asFiles={imagesAsFiles}
          onAsFiles={setImagesAsFiles}
        />
        <AgentPreflightNotice harness={props.harness} />
        <ComposerNotices
          submit={submit}
          error={shownError}
          status={stash.stash.notice ?? intake.notice}
        />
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
