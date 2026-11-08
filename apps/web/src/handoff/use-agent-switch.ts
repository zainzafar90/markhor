import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { invalidateAccounts } from "../accounts/accounts-queries.ts";
import { useAppSession } from "../app/app-context.tsx";
import { useOfflineReason } from "../connection/use-offline-reason.ts";
import { conversationsKey, handoffKey } from "../environments/env-query-keys.ts";
import { useActiveRunId, useNewestAwaiting } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { agentOfSummary } from "./handoff-agent-key.ts";
import { switchFailure } from "./handoff-failure.ts";
import { switchBlockedReason } from "./handoff-pick-reason.ts";
import type { PickTarget } from "./handoff-picker-items.ts";

type SwitchState = { kind: "idle" } | { kind: "working" } | { kind: "failed"; message: string };

export type AgentSwitch = {
  reason: string | null;
  working: boolean;
  failure: string | null;
  choose(target: PickTarget): void;
};

export function useAgentSwitch(
  store: TranscriptStore,
  summary: ConversationSummary | null,
): AgentSwitch {
  const session = useAppSession();
  const client = useQueryClient();
  const offline = useOfflineReason();
  const running = useActiveRunId(store) !== null;
  const awaiting = useNewestAwaiting(store) !== null;
  const [state, setState] = useState<SwitchState>({ kind: "idle" });
  const chat = store.conversationId;
  const envKey = session.environment.key;

  async function refresh(): Promise<void> {
    await Promise.all([
      client.invalidateQueries({ queryKey: conversationsKey(envKey) }),
      client.invalidateQueries({ queryKey: handoffKey(envKey, chat) }),
      invalidateAccounts(client, envKey),
    ]);
  }

  async function choose(target: PickTarget): Promise<void> {
    setState({ kind: "working" });

    const result = await session.api.switchAgent(chat, {
      ...target,
      last_ordinal: store.blocks.newestUserOrdinal(),
      ...(summary === null ? {} : { expected_agent: agentOfSummary(summary) }),
    });

    if (result.kind === "ok") {
      setState({ kind: "idle" });
      await refresh();
      return;
    }

    if (result.kind === "rejected" && result.status === 401) {
      session.reportUnauthorized();
    }

    console.error("markhor: agent switch failed", { chat, kind: result.kind });

    const failure = switchFailure(result);

    setState({ kind: "failed", message: failure.message });

    if (failure.refresh) {
      await refresh();
    }
  }

  return {
    reason: switchBlockedReason({ offline, busy: running || awaiting }),
    working: state.kind === "working",
    failure: state.kind === "failed" ? state.message : null,
    choose: (target) => void choose(target),
  };
}
