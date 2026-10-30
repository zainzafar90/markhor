import type { ReactElement } from "react";

import { AttachmentPicker } from "../attachments/attachment-picker.tsx";
import { DictationMic } from "../dictation/dictation-mic.tsx";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import type { SteerMode } from "../steer/steer-gate.ts";
import { ComposerActions } from "./composer-actions.tsx";
import { ComposerMore } from "./composer-more.tsx";
import type { ComposerStash } from "./stash/use-composer-stash.ts";
import type { ComposerSubmit } from "./use-composer-submit.ts";
import type { ComposerText } from "./use-composer-text.ts";

/* desktop: attach and mode left; model, mic and send right */
export function ComposerBarDesk(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  mode: ReactElement | null;
  model: ReactElement;
  plan: ChatSetting | null;
  steerMode: SteerMode | null;
  draft: ComposerText;
  stash: ComposerStash;
  submit: ComposerSubmit;
  running: boolean;
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement {
  return (
    <div className="composer-bar composer-bar-desk">
      <AttachmentPicker onFiles={props.onFiles} />
      {props.mode}
      <ComposerMore
        envLabel={props.workspace.envLabel}
        draft={props.draft}
        stash={props.stash}
        plan={props.plan}
        steerMode={props.steerMode}
        onFiles={props.onFiles}
        onNotice={props.onNotice}
      />
      <span className="composer-bar-model">{props.model}</span>
      <DictationMic draft={props.draft} conversationId={props.conversationId} />
      <ComposerActions submit={props.submit} running={props.running} />
    </div>
  );
}
