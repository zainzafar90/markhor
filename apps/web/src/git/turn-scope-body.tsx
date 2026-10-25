import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { TurnSummary, TurnUntil } from "../contract/turn-diff-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { TurnDiffBody } from "./turn-diff-body.tsx";
import { turnUnavailable } from "./turn-diff-text.ts";
import { turnDiffQuery } from "./use-turn-diffs.ts";

/* one turn, or a span of turns: unavailable states say so before any request */
export function TurnScopeBody(props: {
  conversationId: string;
  envLabel: string;
  turn: TurnSummary;
  until: TurnUntil;
}): ReactElement {
  const { turn, until } = props;
  const session = useAppSession();
  const unavailable = until.kind === "now" ? null : turnUnavailable(turn);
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
      {load?.kind === "ok" && <TurnDiffBody diff={load.diff} />}
    </>
  );
}
