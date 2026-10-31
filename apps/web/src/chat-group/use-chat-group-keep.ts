import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import { conversationsKey, envRootKey } from "../environments/env-query-keys.ts";
import { keepChat } from "./chat-group-keep.ts";

export type KeepState =
  | { kind: "idle" }
  | { kind: "confirm"; conversationId: string; label: string }
  | { kind: "pending"; conversationId: string; label: string }
  | { kind: "failed"; conversationId: string; label: string; message: string };

export type ChatGroupKeep = {
  state: KeepState;
  ask(conversationId: string, label: string): void;
  confirm(): void;
  cancel(): void;
};

export function useChatGroupKeep(
  session: AppSession,
  groupId: string,
  onKept: (conversationId: string) => void,
): ChatGroupKeep {
  const client = useQueryClient();
  const [state, setState] = useState<KeepState>({ kind: "idle" });

  async function run(conversationId: string, label: string): Promise<void> {
    setState({ kind: "pending", conversationId, label });

    const outcome = await keepChat(session.api, groupId, conversationId, session.environment.label);

    if (outcome.kind === "unauthorized") {
      session.reportUnauthorized();
      setState({ kind: "failed", conversationId, label, message: "Not authorized" });
      return;
    }

    if (outcome.kind === "failed") {
      setState({ kind: "failed", conversationId, label, message: outcome.message });
      return;
    }

    const envKey = session.environment.key;

    await client.invalidateQueries({ queryKey: conversationsKey(envKey) });
    void client.invalidateQueries({ queryKey: envRootKey(envKey) });
    setState({ kind: "idle" });
    onKept(outcome.reply.kept);
  }

  return {
    state,
    ask: (conversationId, label) => setState({ kind: "confirm", conversationId, label }),
    confirm() {
      if (state.kind === "confirm" || state.kind === "failed") {
        void run(state.conversationId, state.label);
      }
    },
    cancel: () => setState({ kind: "idle" }),
  };
}
