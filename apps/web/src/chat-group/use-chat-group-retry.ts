import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { CreateChatGroup } from "../contract/conversation/chat-group-request-contract.ts";
import { conversationsKey, envRootKey } from "../environments/env-query-keys.ts";
import { clearPendingFor, readPending } from "./chat-group-pending.ts";
import { postChatGroup } from "./chat-group-send.ts";
import { nextSendState } from "./chat-group-send-state.ts";

export type GroupRetry = {
  /* null: nothing saved to resend */
  retry: (() => void) | null;
  busy: boolean;
  problem: string | null;
};

export function useChatGroupRetry(session: AppSession, groupId: string): GroupRetry {
  const client = useQueryClient();
  const [saved, setSaved] = useState(() => readPending(session.storage, groupId));
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  async function resend(request: CreateChatGroup): Promise<void> {
    setBusy(true);

    const outcome = await postChatGroup(session.api, request);

    if (outcome.kind === "unauthorized") {
      session.reportUnauthorized();
    }

    const settled = nextSendState(outcome, session.environment.label);

    if (!settled.keepRequest) {
      clearPendingFor(session.storage, request.targets[0]?.conversation_id ?? groupId, request);
      setSaved({ kind: "none" });
    }

    setProblem(settled.state.kind === "failed" ? settled.state.message : null);
    setBusy(false);

    if (outcome.kind === "sent") {
      const envKey = session.environment.key;

      await client.invalidateQueries({ queryKey: conversationsKey(envKey) });
      void client.invalidateQueries({ queryKey: envRootKey(envKey) });
    }
  }

  if (saved.kind !== "found") {
    return { retry: null, busy, problem };
  }

  const { request } = saved;

  return { retry: () => void resend(request), busy, problem };
}
