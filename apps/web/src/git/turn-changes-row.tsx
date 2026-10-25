import { use, type ReactElement } from "react";

import { TurnDiffLinkContext } from "./turn-diff-link.tsx";
import { turnRowText } from "./turn-diff-text.ts";
import { useTurnSummary } from "./use-turn-diffs.ts";

/* drawn from the stored summary; painting it runs no git */
export function TurnChanges(props: {
  conversationId: string;
  runId: string | null;
}): ReactElement | null {
  const turn = useTurnSummary(props.conversationId, props.runId);
  const open = use(TurnDiffLinkContext);
  const text = turn === null ? null : turnRowText(turn);

  if (turn === null || text === null) {
    return null;
  }

  if (open === null) {
    return <p className="turn-changes">{text}</p>;
  }

  return (
    <button type="button" className="turn-changes" onClick={() => open(turn.run_id)}>
      {text}
    </button>
  );
}
