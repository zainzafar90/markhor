import { useQuery, type UseQueryResult } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import { useAccounts } from "../accounts/use-accounts.ts";
import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { handoffKey } from "../environments/env-query-keys.ts";
import type { HandoffPreview } from "../contract/transfer/handoff-preview-contract.ts";
import { chipView, type ChipPreview, type ChipView } from "./handoff-chip-view.ts";

export type HandoffChipState = {
  view: ChipView | null;
  retry(): void;
};

function targetKey(summary: ConversationSummary): string {
  return [
    summary.harness,
    summary.acp_agent ?? "",
    summary.account_id ?? "",
    summary.default_model,
  ].join(":");
}

function previewOf(query: UseQueryResult<HandoffPreview, Error>): ChipPreview {
  if (query.data !== undefined) {
    return query.data.pending === null
      ? { kind: "loading" }
      : { kind: "ready", preview: query.data };
  }

  return query.isError ? { kind: "failed", message: query.error.message } : { kind: "loading" };
}

export function useHandoffChip(
  conversationId: string,
  summary: ConversationSummary | null,
): HandoffChipState {
  const session = useAppSession();
  const { environment } = useSyncSnapshot();
  const pending = summary?.pending_switch;
  const accounts = useAccounts(summary?.account_id !== undefined);
  const query = useQuery({
    queryKey: [
      ...handoffKey(session.environment.key, conversationId),
      summary === null ? "" : targetKey(summary),
    ],
    queryFn: () => apiValue(session, session.api.getHandoff(conversationId)),
    enabled: pending !== undefined,
    retry: false,
  });

  if (summary === null || pending === undefined) {
    return { view: null, retry: () => undefined };
  }

  return {
    view: chipView({
      target: {
        harness: summary.harness,
        ...(summary.acp_agent === undefined ? {} : { acp_agent: summary.acp_agent }),
        ...(summary.account_id === undefined ? {} : { account: summary.account_id }),
        model: summary.default_model,
      },
      pending,
      preview: previewOf(query),
      acpAgents: environment?.acp_agents ?? [],
      accounts,
    }),
    retry: () => void query.refetch(),
  };
}
