import { useEffect, useRef, type ReactElement, type ReactNode } from "react";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { useDeckAsk, useDeckDecision } from "./use-deck-ask.ts";
import { cardDecision } from "../state/deck-key-model.ts";

export function Decision(props: {
  row: ChatRow;
  approvalId: string;
  disabled?: boolean;
}): ReactElement {
  const { state, decide } = useDeckDecision(props.row, props.approvalId);
  const busy = state.kind === "sending" || props.disabled === true;
  const root = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const card = root.current?.closest<HTMLElement>(".deck-card");

    if (!card || busy) {
      return;
    }

    const listener = (event: KeyboardEvent): void => {
      const target = event.target;

      const typing =
        target instanceof HTMLElement &&
        (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName));
      const decision = cardDecision(event, {
        focused: card.contains(document.activeElement),
        typing,
        busy,
      });

      if (decision === null) {
        return;
      }

      event.preventDefault();
      decide(decision);
    };

    card.addEventListener("keydown", listener);

    return () => card.removeEventListener("keydown", listener);
  }, [busy, decide]);

  return (
    <>
      <button
        ref={root}
        type="button"
        className="deck-ask-button"
        aria-keyshortcuts="Y"
        disabled={busy}
        onClick={() => decide("allow")}
      >
        Yes
      </button>
      <button
        type="button"
        className="deck-ask-button"
        aria-keyshortcuts="N"
        disabled={busy}
        onClick={() => decide("deny")}
      >
        No
      </button>
      {state.kind === "failed" && (
        <span className="deck-ask-error" role="alert">
          {state.message}
        </span>
      )}
    </>
  );
}

export function asksYou(row: ChatRow): boolean {
  return row.attention === "approval" || row.attention === "question";
}

/* approval: Yes and No here; question: answer in the chat */
export function DeckCardAsk(props: {
  row: ChatRow;
  status: ReactNode;
  onOpen(): void;
}): ReactElement | null {
  const { row } = props;
  const asks = asksYou(row);
  const { ask, decidable } = useDeckAsk(row, asks);

  if (!asks) {
    return null;
  }

  return (
    <>
      {ask !== null && <p className="deck-ask-text">{ask.summary}</p>}
      <div className="deck-line deck-ask-foot">
        {props.status}
        <div className="deck-ask-actions">
          {ask?.kind === "approval" ? (
            <Decision row={row} approvalId={ask.approvalId} disabled={!decidable} />
          ) : (
            <button type="button" className="deck-ask-button" onClick={props.onOpen}>
              {row.attention === "question" ? "Answer" : "Open"}
            </button>
          )}
        </div>
      </div>
    </>
  );
}
