import type { ReactElement } from "react";

import { AttachmentPicker } from "../attachments/attachment-picker.tsx";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import type { SteerMode } from "../steer/steer-gate.ts";
import { ComposerActions } from "./composer-actions.tsx";
import { ComposerMachine } from "./composer-machine.tsx";
import { ComposerMore } from "./composer-more.tsx";
import type { PromptHistory } from "./history/use-prompt-history.ts";
import type { ComposerStash } from "./stash/use-composer-stash.ts";
import type { ComposerSubmit } from "./use-composer-submit.ts";
import type { ComposerText } from "./use-composer-text.ts";

/* desktop: chips on the left, attach, Stop and send on the right */
export function ComposerBarDesk(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  controls: ReactElement;
  plan: ChatSetting | null;
  steerMode: SteerMode | null;
  draft: ComposerText;
  history: PromptHistory;
  stash: ComposerStash;
  submit: ComposerSubmit;
  running: boolean;
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement {
  const { workspace } = props;

  return (
    <div className="composer-bar composer-bar-desk">
      {props.controls}
      <ComposerMachine label={workspace.envLabel} />
      <ComposerMore
        conversationId={props.conversationId}
        listed={workspace.summary !== null}
        draft={props.draft}
        history={props.history}
        stash={props.stash}
        plan={props.plan}
        steerMode={props.steerMode}
        onFiles={props.onFiles}
        onNotice={props.onNotice}
      />
      <AttachmentPicker onFiles={props.onFiles} />
      <ComposerActions submit={props.submit} running={props.running} />
    </div>
  );
}
