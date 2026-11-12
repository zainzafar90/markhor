import type { ReactElement } from "react";

import { AttachmentPicker } from "../attachments/attachment-picker.tsx";
import { DictationMic } from "../dictation/offer/dictation-slot.tsx";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import type { SteerMode } from "../steer/steer-gate.ts";
import { ComposerActions } from "./composer-actions.tsx";
import { ComposerMore } from "./composer-more.tsx";
import { useNewLineHint } from "./keys/use-composer-placeholder.ts";
import type { ComposerStash } from "./stash/use-composer-stash.ts";
import type { ComposerSubmit } from "./composer-submit-state.ts";
import type { ComposerText } from "./use-composer-text.ts";
import "../styles/composer-bar-desk.css";
import "../styles/composer-quiet.css";

export function ComposerBarDesk(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  /* mode chip and plan button */
  mode: ReactElement | null;
  model: ReactElement;
  steerMode: SteerMode | null;
  draft: ComposerText;
  stash: ComposerStash;
  submit: ComposerSubmit;
  running: boolean;
  /* phones keep the mic beside the text */
  micInBar: boolean;
  recall: (() => void) | null;
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement {
  const newLine = useNewLineHint();

  return (
    <div className="composer-bar composer-bar-desk">
      <AttachmentPicker onFiles={props.onFiles} />
      <ComposerMore
        envKey={props.workspace.envKey}
        envLabel={props.workspace.envLabel}
        conversationId={props.conversationId}
        draft={props.draft}
        stash={props.stash}
        steerMode={props.steerMode}
        recall={props.recall}
        onFiles={props.onFiles}
        onNotice={props.onNotice}
      />
      {props.mode}
      <span className="composer-bar-hint" aria-hidden>
        {newLine}
      </span>
      <span className="composer-bar-model">{props.model}</span>
      {props.micInBar && <DictationMic draft={props.draft} conversationId={props.conversationId} />}
      <ComposerActions submit={props.submit} running={props.running} />
    </div>
  );
}
