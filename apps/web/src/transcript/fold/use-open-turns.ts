import { useCallback, useState } from "react";

import type { OpenTurns } from "../view/transcript-rows.ts";
import type { TurnFolds } from "./turn-fold.ts";

const NONE: OpenTurns = new Set();

/* kept for the page session, per chat */
const remembered = new Map<string, OpenTurns>();

export type OpenTurnsControl = {
  open: OpenTurns;
  toggle(runId: string): void;
  /* opens the turn that hides this block */
  reveal(blockId: string): void;
};

export function withTurnToggled(open: OpenTurns, runId: string): OpenTurns {
  const next = new Set(open);

  if (!next.delete(runId)) {
    next.add(runId);
  }

  return next;
}

/* same set back when nothing changes */
export function withTurnRevealed(open: OpenTurns, turns: TurnFolds, blockId: string): OpenTurns {
  const runId = turns.work.get(blockId)?.runId;

  return runId === undefined || open.has(runId) ? open : new Set([...open, runId]);
}

export function useOpenTurns(conversationId: string, turns: TurnFolds): OpenTurnsControl {
  const [state, setState] = useState(() => ({
    conversationId,
    open: remembered.get(conversationId) ?? NONE,
  }));

  if (state.conversationId !== conversationId) {
    setState({ conversationId, open: remembered.get(conversationId) ?? NONE });
  }

  const update = useCallback(
    (change: (open: OpenTurns) => OpenTurns) => {
      setState((previous) => {
        const next = change(previous.open);

        if (next === previous.open) {
          return previous;
        }

        remembered.set(conversationId, next);

        return { conversationId, open: next };
      });
    },
    [conversationId],
  );

  const toggle = useCallback(
    (runId: string) => update((open) => withTurnToggled(open, runId)),
    [update],
  );
  const reveal = useCallback(
    (blockId: string) => update((open) => withTurnRevealed(open, turns, blockId)),
    [turns, update],
  );

  return { open: state.conversationId === conversationId ? state.open : NONE, toggle, reveal };
}
