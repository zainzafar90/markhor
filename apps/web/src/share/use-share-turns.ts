import { useEffect, useState } from "react";

import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { shareTurnChoices, type TurnChoice } from "./share-turn-choices.ts";

const SLOTS = 400;

export type TurnChoices =
  | { kind: "loading" }
  | { kind: "ready"; choices: TurnChoice[] }
  | { kind: "failed" };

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
            ? { kind: "ready", choices: shareTurnChoices(reply.value) }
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
