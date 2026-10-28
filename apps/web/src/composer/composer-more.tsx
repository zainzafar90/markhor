import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

import { WindowCaptureButton } from "../attachments/window-capture-button.tsx";
import { ContextIndicator } from "../context/context-indicator.tsx";
import { PlanToggle } from "../controls/composer-controls.tsx";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { SteerModeControl } from "../steer/steer-mode-control.tsx";
import type { SteerMode } from "../steer/steer-gate.ts";
import { RecallButton } from "./history/recall-button.tsx";
import type { PromptHistory } from "./history/use-prompt-history.ts";
import { StashMenu } from "./stash/stash-menu.tsx";
import type { ComposerStash } from "./stash/use-composer-stash.ts";
import type { ComposerText } from "./use-composer-text.ts";
import "../styles/desktop-composer-more.css";

function Row(props: { label: string; children: ReactNode }): ReactElement {
  return (
    <div className="composer-more-row">
      <span className="composer-more-label">{props.label}</span>
      {props.children}
    </div>
  );
}

/* desktop footer: what the chips leave out, still one key away */
export function ComposerMore(props: {
  conversationId: string;
  listed: boolean;
  draft: ComposerText;
  history: PromptHistory;
  stash: ComposerStash;
  plan: ChatSetting | null;
  steerMode: SteerMode | null;
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement {
  const { stash, draft } = props;
  const [manual, setManual] = useState(false);
  const root = useRef<HTMLSpanElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  /* the stash shortcut opens it without a click */
  const shown = manual || stash.open;

  useEffect(() => {
    if (!manual) {
      return;
    }

    const away = (event: PointerEvent): void => {
      if (event.target instanceof Node && !root.current?.contains(event.target)) {
        setManual(false);
      }
    };

    document.addEventListener("pointerdown", away);

    return () => document.removeEventListener("pointerdown", away);
  }, [manual]);

  return (
    <span
      ref={root}
      className="composer-more"
      onKeyDown={(event) => {
        if (event.key === "Escape" && manual) {
          event.preventDefault();
          event.stopPropagation();
          setManual(false);
          trigger.current?.focus();
        }
      }}
    >
      <button
        ref={trigger}
        type="button"
        className="composer-more-chip"
        aria-label="More composer options"
        aria-haspopup="true"
        aria-expanded={shown}
        title="Plan mode, stash, recall, screenshot, context"
        onClick={() => setManual(!manual)}
      >
        …
      </button>
      {shown && (
        <div className="composer-more-pop" role="group" aria-label="More composer options">
          {props.plan && (
            <Row label="Plan mode">
              <PlanToggle plan={props.plan} />
            </Row>
          )}
          {props.steerMode && (
            <Row label="While the agent runs">
              <SteerModeControl mode={props.steerMode} />
            </Row>
          )}
          <Row label="Drafts">
            <StashMenu
              stash={stash.stash}
              draft={draft.text}
              open={stash.open}
              onOpen={stash.setOpen}
              onSave={stash.save}
              onRestore={stash.restore}
            />
          </Row>
          <Row label="Earlier messages">
            <RecallButton draft={draft} history={props.history} />
          </Row>
          <Row label="Screenshot">
            <WindowCaptureButton onFiles={props.onFiles} onNotice={props.onNotice} />
          </Row>
          <Row label="Context">
            <ContextIndicator conversationId={props.conversationId} listed={props.listed} />
          </Row>
        </div>
      )}
    </span>
  );
}
