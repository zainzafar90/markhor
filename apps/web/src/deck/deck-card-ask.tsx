import { useEffect, useRef, type ReactElement } from "react";

import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { useDeckAsk, useDeckDecision } from "./use-deck-ask.ts";

export function Decision(props: { row: ChatRow; approvalId: string }): ReactElement {
  const { state, decide } = useDeckDecision(props.row, props.approvalId);
  const busy = state.kind === "sending";
  const root = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const card = root.current?.closest<HTMLElement>(".deck-card");

    if (!card || busy) {
      return;
    }

    const listener = (event: KeyboardEvent): void => {
      const target = event.target;

      if (
        event.defaultPrevented ||
        event.repeat ||
        event.isComposing ||
        event.metaKey ||
        event.ctrlKey ||
        event.altKey ||
        event.shiftKey
      ) {
        return;
      }

      if (
        target instanceof HTMLElement &&
        (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName))
      ) {
        return;
      }

      const key = event.key.toLowerCase();

      if (key !== "y" && key !== "n") {
        return;
      }

      event.preventDefault();
      decide(key === "y" ? "allow" : "deny");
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

/* approval: Yes and No here; question: answer in the chat */
export function DeckCardAsk(props: { row: ChatRow; onOpen(): void }): ReactElement | null {
  const { row } = props;
  const asks = row.attention === "approval" || row.attention === "question";
  const ask = useDeckAsk(row, asks);

  if (!asks) {
    return null;
  }

  return (
    <div className="deck-ask">
      {ask !== null && <p className="deck-ask-text">{ask.summary}</p>}
      <div className="deck-ask-actions">
        {ask?.kind === "approval" ? (
          <Decision row={row} approvalId={ask.approvalId} />
        ) : (
          <button type="button" className="deck-ask-button" onClick={props.onOpen}>
            {row.attention === "question" ? "Answer" : "Open"}
          </button>
        )}
      </div>
    </div>
  );
}
