import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import { sendApprovalDecision } from "../approvals/approval-decision.ts";
import { useAppSession } from "../app/app-context.tsx";
import { failureMessage } from "../api/markhor-api.ts";
import type { Decision } from "../contract/approval-contract.ts";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { chatKey, conversationsKey } from "../environments/env-query-keys.ts";
import { canDecide, resolveAsk } from "../status/chat-ask.ts";
import { pendingAsk, type DeckAsk } from "./deck-ask.ts";

const askKey = chatKey("deck-ask");

/* a new approval id refetches the detail */
function askId(row: ChatRow): string {
  return row.ask?.kind === "approval" ? row.ask.approvalId : "";
}

const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/* read once per change; null: none */
export function useDeckAsk(
  row: ChatRow,
  wanted: boolean,
): { ask: DeckAsk | null; decidable: boolean } {
  const session = useAppSession();
  const query = useQuery({
    queryKey: [...askKey(row.envKey, row.id), row.lastActivityAt, askId(row)],
    enabled: wanted,
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: async (): Promise<DeckAsk | null> => {
      const result = await session.api.getBlocks(row.id, null);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return pendingAsk(result.value.blocks);
    },
  });

  const fetched = query.data ?? null;

  return { ask: resolveAsk(row.ask, fetched), decidable: canDecide(fetched) };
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
