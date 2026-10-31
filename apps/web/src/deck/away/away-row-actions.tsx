import type { ReactElement } from "react";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { useGitStatus } from "../../git/use-git-status.ts";
import type { AwayReason } from "./away-reason.ts";
import { Decision } from "../card/deck-card-ask.tsx";
import type { DeckAsk } from "../card/deck-ask.ts";
import { usePeekReply } from "../peek/use-peek-reply.ts";

export function CommitAndPush(props: { row: ChatRow }): ReactElement | null {
  const { status } = useGitStatus(props.row.id, true);
  const { state, send } = usePeekReply(props.row.id);

  if (status === null || (status.uncommitted === 0 && (status.unpushed ?? 0) === 0)) {
    return null;
  }

  return (
    <>
      <button
        type="button"
        className="deck-ask-button"
        disabled={state.kind === "sent"}
        onClick={() => send("commit and push")}
      >
        {state.kind === "sent" ? "Asked" : "Commit and push"}
      </button>
      {state.kind === "failed" && (
        <span className="deck-ask-error" role="alert">
          {state.message}
        </span>
      )}
    </>
  );
}

/* in place: decide, ship or open without leaving the summary */
export function AwayRowActions(props: {
  row: ChatRow;
  reason: AwayReason;
  ask: DeckAsk | null;
  decidable: boolean;
  onOpen(): void;
}): ReactElement {
  const { row, reason, ask, decidable } = props;

  return (
    <div className="away-row-actions">
      {ask?.kind === "approval" && (
        <Decision row={row} approvalId={ask.approvalId} disabled={!decidable} />
      )}
      {reason === "finished" && <CommitAndPush row={row} />}
      <button type="button" className="deck-ask-button" onClick={props.onOpen}>
        Open
      </button>
    </div>
  );
}
