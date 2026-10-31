import { useState, type ReactElement } from "react";

import type { PeekView } from "./use-deck-peek-data.ts";
import { usePeekReply } from "./use-peek-reply.ts";
import { replyDraft } from "./deck-reply-model.ts";
import type { DeckDecision } from "../card/use-deck-ask.ts";

function Said(props: { who: string; text: string | null }): ReactElement | null {
  if (props.text === null) {
    return null;
  }

  return (
    <p className="peek-said">
      <span className="peek-who">{props.who}</span>
      {props.text}
    </p>
  );
}

function Question(props: {
  data: PeekView;
  decision: DeckDecision;
  onYes(): void;
  onNo(): void;
}): ReactElement | null {
  const { ask } = props.data;

  if (ask === null) {
    return null;
  }

  const busy = props.decision.kind === "sending";

  return (
    <div className="peek-ask">
      <p className="peek-ask-text">{ask.summary}</p>
      {ask.kind === "approval" && !props.data.decidable && (
        <p className="peek-ask-text">Open to review</p>
      )}
      {ask.kind === "approval" && (
        <div className="peek-ask-actions">
          <button
            type="button"
            className="deck-ask-button"
            disabled={busy || !props.data.decidable}
            onClick={props.onYes}
          >
            Yes <kbd>Y</kbd>
          </button>
          <button
            type="button"
            className="deck-ask-button"
            disabled={busy || !props.data.decidable}
            onClick={props.onNo}
          >
            No <kbd>N</kbd>
          </button>
          {props.decision.kind === "failed" && (
            <span className="deck-ask-error" role="alert">
              {props.decision.message}
            </span>
          )}
        </div>
      )}
    </div>
  );
}

export function ReplyField(props: {
  conversationId: string;
  onDraftChange?(nonempty: boolean): void;
}): ReactElement {
  const { state, send } = usePeekReply(props.conversationId);
  const [text, setText] = useState("");

  return (
    <div className="peek-reply">
      <input
        className="peek-reply-input"
        aria-label="Reply to this chat"
        placeholder="Reply…"
        value={text}
        onChange={(event) => {
          setText(event.target.value);
          props.onDraftChange?.(event.target.value !== "");
        }}
        onKeyDown={(event) => {
          const body = text.trim();

          if (event.key !== "Enter" || event.nativeEvent.isComposing || body === "") {
            return;
          }

          const next = replyDraft(text, send(body));

          setText(next);
          props.onDraftChange?.(next !== "");
        }}
      />
      {state.kind === "sent" && <span className="peek-reply-note">Sent</span>}
      {state.kind === "failed" && (
        <span className="deck-ask-error" role="alert">
          {state.message}
        </span>
      )}
    </div>
  );
}

export function DeckPeekBody(props: {
  conversationId: string;
  data: PeekView | null;
  decision: DeckDecision;
  onYes(): void;
  onNo(): void;
  onDraftChange?(nonempty: boolean): void;
}): ReactElement {
  const { data } = props;

  return (
    <div className="peek-body">
      {data === null ? (
        <p className="peek-faint">Reading the chat…</p>
      ) : (
        <>
          <Said who="You" text={data.exchange.user} />
          <Said who="Agent" text={data.exchange.agent} />
          <Question data={data} decision={props.decision} onYes={props.onYes} onNo={props.onNo} />
        </>
      )}
      <ReplyField
        key={props.conversationId}
        conversationId={props.conversationId}
        onDraftChange={props.onDraftChange}
      />
    </div>
  );
}
