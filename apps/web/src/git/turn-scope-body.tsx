import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { TurnSummary, TurnUntil } from "../contract/turn-diff-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import type { ChatSpan } from "./diff-scope.ts";
import { TurnDiffBody } from "./turn-diff-body.tsx";
import { chatLabel, HONEST_LABEL, NOW_LABEL, turnUnavailable } from "./turn-diff-text.ts";
import { turnDiffQuery } from "./use-turn-diffs.ts";

function labelOf(until: TurnUntil, chat: ChatSpan | undefined): string {
  if (chat !== undefined) {
    return chatLabel(chat);
  }

  return until.kind === "now" ? NOW_LABEL : HONEST_LABEL;
}

/* one turn, a span of turns, or the whole chat: unavailable states say so before any request */
export function TurnScopeBody(props: {
  conversationId: string;
  envLabel: string;
  turn: TurnSummary;
  until: TurnUntil;
  chat?: ChatSpan;
}): ReactElement {
  const { turn, until, chat } = props;
  const session = useAppSession();
  /* a chat span only needs the first start saved; the server says if it is not */
  const unavailable = until.kind === "now" || chat !== undefined ? null : turnUnavailable(turn);
  const query = useQuery({
    ...turnDiffQuery(session, props.conversationId, turn.run_id, until),
    enabled: unavailable === null,
  });
  const load = query.data;

  if (unavailable !== null) {
    return (
      <p className="turn-label" role="note">
        {unavailable}
      </p>
    );
  }

  return (
    <>
      {query.isPending && <p className="panel-muted">Reading the turn…</p>}
      {load?.kind === "failed" && (
        <p className="panel-muted" role="alert">
          {workspaceErrorCopy(load.result, { envLabel: props.envLabel })}
        </p>
      )}
      {load?.kind === "ok" && (
        <TurnDiffBody
          conversationId={props.conversationId}
          envLabel={props.envLabel}
          diff={load.diff}
          label={labelOf(until, chat)}
        />
      )}
    </>
  );
}
