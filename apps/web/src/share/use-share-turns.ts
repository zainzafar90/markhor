import { useEffect, useState } from "react";

import type { TimelineTurns } from "../contract/timeline-contract.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";

export type TurnChoice = { ordinal: number; label: string };

/* a turn per group up to 400 turns; past that each group names its first */
const SLOTS = 400;

export type TurnChoices =
  | { kind: "loading" }
  | { kind: "ready"; choices: TurnChoice[] }
  | { kind: "failed" };

function choicesOf(turns: TimelineTurns): TurnChoice[] {
  let seen = 0;

  return turns.groups.map((group) => {
    const choice = { ordinal: group.ordinal, label: `Turn ${seen + 1}` };

    seen += group.turns;
    return choice;
  });
}

export function useShareTurns(envKey: string, conversationId: string): TurnChoices {
  const environments = useEnvironments();
  const session = sessionFor(environments, envKey);
  const [state, setState] = useState<TurnChoices>({ kind: "loading" });

  useEffect(() => {
    if (!session) {
      return undefined;
    }

    let current = true;

    void session.api.listTurns(conversationId, SLOTS).then((reply) => {
      if (current) {
        setState(
          reply.kind === "ok"
            ? { kind: "ready", choices: choicesOf(reply.value) }
            : { kind: "failed" },
        );
      }
    });

    return () => {
      current = false;
    };
  }, [session, conversationId]);

  return session ? state : { kind: "failed" };
}
