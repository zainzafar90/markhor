import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import { sendApprovalDecision } from "../approvals/approval-decision.ts";
import { useAppSession } from "../app/app-context.tsx";
import { failureMessage } from "../api/zenro-api.ts";
import type { Decision } from "../contract/approval-contract.ts";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { chatKey, conversationsKey } from "../environments/env-query-keys.ts";
import { resolveAsk } from "../status/chat-ask.ts";
import { pendingAsk, type DeckAsk } from "./deck-ask.ts";

const askKey = chatKey("deck-ask");

const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/* summary names the ask; older servers read blocks */
export function useDeckAsk(row: ChatRow, wanted: boolean): DeckAsk | null {
  const session = useAppSession();
  const query = useQuery({
    queryKey: [...askKey(row.envKey, row.id), row.lastActivityAt],
    enabled: wanted && row.ask === undefined,
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: async (): Promise<DeckAsk | null> => {
      const result = await session.api.getBlocks(row.id, null);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return pendingAsk(result.value.blocks);
    },
  });

  return resolveAsk(row.ask, query.data ?? null);
}

export type DeckDecision =
  | { kind: "idle" }
  | { kind: "sending" }
  | { kind: "failed"; message: string };

export function useDeckDecision(
  row: ChatRow,
  approvalId: string,
): { state: DeckDecision; decide(decision: Decision): void } {
  const { api, reportUnauthorized } = useAppSession();
  const client = useQueryClient();
  const [state, setState] = useState<DeckDecision>({ kind: "idle" });

  const decide = useCallback(
    (decision: Decision): void => {
      setState({ kind: "sending" });
      void sendApprovalDecision({ api, sleep }, approvalId, decision).then((outcome) => {
        if (outcome.kind === "failed") {
          if (outcome.code === "unauthorized") {
            reportUnauthorized();
          }

          setState({ kind: "failed", message: outcome.message });
          return;
        }

        setState({ kind: "idle" });
        void client.invalidateQueries({ queryKey: conversationsKey(row.envKey) });
      });
    },
    [api, approvalId, client, reportUnauthorized, row.envKey],
  );

  return { state, decide };
}
