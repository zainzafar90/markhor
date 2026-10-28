import { useSyncExternalStore, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import { AttachmentPicker } from "../attachments/attachment-picker.tsx";
import { WindowCaptureButton } from "../attachments/window-capture-button.tsx";
import { ContextIndicator } from "../context/context-indicator.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { ComposerControls } from "../controls/composer-controls.tsx";
import type { ChatControls } from "../controls/use-chat-controls.ts";
import { HandoffAgentMenu } from "../handoff/handoff-agent-menu.tsx";
import type { ComposerHandoff } from "../handoff/use-composer-handoff.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import type { ChatModel } from "../models/use-chat-model.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import { SteerModeControl } from "../steer/steer-mode-control.tsx";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { ComposerActions } from "./composer-actions.tsx";
import { RecallButton } from "./history/recall-button.tsx";
import type { PromptHistory } from "./history/use-prompt-history.ts";
import { StashMenu } from "./stash/stash-menu.tsx";
import type { ComposerStash } from "./stash/use-composer-stash.ts";
import type { ComposerSubmit } from "./use-composer-submit.ts";
import type { ComposerText } from "./use-composer-text.ts";

/* controls on the left, actions on the right */
export function ComposerBar(props: {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
  defaultModel: string | null;
  workspace: ChatWorkspace;
  chat: ChatModel;
  controls: ChatControls;
  draft: ComposerText;
  history: PromptHistory;
  stash: ComposerStash;
  submit: ComposerSubmit;
  handoff: ComposerHandoff;
  running: boolean;
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement {
  const { environment } = useSyncSnapshot();
  const desktop = useDrawerScope() === null;
  const { harness, stash } = props;
  const lastRun = useSyncExternalStore(props.store.blocks.subscribeAny, props.store.runClock.model);
  const acpAgent = props.workspace.summary?.acp_agent;
  const accountId = props.workspace.summary?.account_id;
  const canSteer = harness !== null && (environment?.steer_harnesses.includes(harness) ?? false);

  return (
    <div className="composer-bar">
      <AttachmentPicker onFiles={props.onFiles} />
      <WindowCaptureButton onFiles={props.onFiles} onNotice={props.onNotice} />
      {harness !== null && props.defaultModel !== null ? (
        <ComposerControls
          harness={harness}
          chat={props.chat}
          controls={props.controls}
          lastRun={lastRun}
          agent={
            <HandoffAgentMenu
              current={{
                harness,
                ...(acpAgent === undefined ? {} : { acp_agent: acpAgent }),
                ...(accountId === undefined ? {} : { account: accountId }),
                model: props.defaultModel,
              }}
              pendingFrom={props.workspace.summary?.pending_switch?.from ?? null}
              agentSwitch={props.handoff.agent}
            />
          }
        />
      ) : (
        <span className="composer-controls">{harness && HARNESS_LABEL[harness]}</span>
      )}
      {desktop && (
        <span className="control-static composer-machine" title="Where this chat runs">
          {props.workspace.envLabel}
        </span>
      )}
      {canSteer && (
        <span className="composer-steer-mode">
          <SteerModeControl mode={props.submit.setting} />
        </span>
      )}
      <StashMenu
        stash={stash.stash}
        draft={props.draft.text}
        open={stash.open}
        onOpen={stash.setOpen}
        onSave={stash.save}
        onRestore={stash.restore}
      />
      <RecallButton draft={props.draft} history={props.history} />
      <ContextIndicator
        conversationId={props.conversationId}
        listed={props.workspace.summary !== null}
      />
      <ComposerActions submit={props.submit} running={props.running} />
    </div>
  );
}
