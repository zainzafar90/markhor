import { useId, useState, type ReactElement } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { sendChatMessage } from "../../composer/composer-send.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { replyCommandId } from "./next-step-command-id.ts";
import { repliesLocked } from "./next-step-gate.ts";
import type { NextStep } from "../show-tool-output.ts";
import "../agent-show.css";

export function NextStepBox(props: {
  store: TranscriptStore;
  model: string | null;
  closing: { blockId: string; step: NextStep };
  /* handoff or chat-group holds the send */
  blocked: boolean;
}): ReactElement {
  const session = useAppSession();
  const [tapped, setTapped] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const questionId = useId();

  const { blockId, step } = props.closing;
  const done = repliesLocked(tapped, blockId, props.blocked);

  function reply(text: string, index: number): void {
    if (done) {
      return;
    }

    const result = sendChatMessage(
      session,
      props.store,
      text,
      props.model,
      undefined,
      replyCommandId(blockId, index),
    );

    setError(result.kind === "failed" ? result.message : null);

    if (result.kind === "sent") {
      setTapped(blockId);
    }
  }

  return (
    <section className="next-step-box" aria-label="Suggested next step">
      <p className="next-step-recap">{step.recap}</p>
      {step.question !== null && (
        <p className="next-step-question" id={questionId}>
          {step.question}
        </p>
      )}
      {step.replies.length > 0 && (
        <div className="next-step-replies" role="group" aria-labelledby={questionId}>
          {step.replies.map((text, index) => (
            <button
              key={text}
              type="button"
              className="button small"
              disabled={done}
              onClick={() => reply(text, index)}
            >
              {text}
            </button>
          ))}
        </div>
      )}
      {error !== null && (
        <p role="alert" className="message-error">
          {error}
        </p>
      )}
    </section>
  );
}
