import { useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { useAgentReply } from "./composer-quick-model.ts";
import { sendChatMessage } from "./composer-send.ts";
import type { ComposerText } from "./use-composer-text.ts";
import "../styles/desktop-composer.css";

const YES = "Yes, ";

/* desktop: canned replies above the box, then the keys that open menus */
export function ComposerQuick(props: {
  store: TranscriptStore;
  draft: ComposerText;
  model: string | null;
  /* nothing to say to while a handoff or fan-out holds the send */
  blocked: boolean;
}): ReactElement | null {
  const session = useAppSession();
  const [error, setError] = useState<string | null>(null);
  const desktop = useDrawerScope() === null;
  const replied = useAgentReply(props.store);
  const { draft } = props;

  if (!desktop) {
    return null;
  }

  function say(text: string): void {
    const result = sendChatMessage(session, props.store, text, props.model);

    setError(result.kind === "failed" ? result.message : null);
  }

  function startYes(): void {
    if (draft.read() === "") {
      draft.set(YES, YES.length);
    }

    draft.input.current?.focus();
  }

  return (
    <div className="composer-quick">
      {replied && (
        <>
          <button type="button" className="quick-chip" onClick={startYes}>
            Yes, …
          </button>
          <button
            type="button"
            className="quick-chip"
            disabled={props.blocked}
            onClick={() => say("continue")}
          >
            Continue
          </button>
          <button
            type="button"
            className="quick-chip"
            disabled={props.blocked}
            onClick={() => say("commit and push")}
          >
            Commit and push
          </button>
        </>
      )}
      <span className="quick-hint">
        <span className="quick-key">@</span> files · <span className="quick-key">/</span> skills
      </span>
      {error !== null && (
        <span role="alert" className="message-error">
          {error}
        </span>
      )}
    </div>
  );
}
