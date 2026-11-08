import { useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { CreateChatGroup } from "../contract/conversation/chat-group-request-contract.ts";
import { conversationsKey, envRootKey } from "../environments/env-query-keys.ts";
import {
  clearPending,
  clearPendingFor,
  readPending,
  savePendingFor,
  type PendingGroup,
} from "./chat-group-pending.ts";
import { postChatGroup } from "./chat-group-send.ts";
import { nextSendState, type ChatGroupSendState } from "./chat-group-send-state.ts";

export type ChatGroupSendControls = {
  state: ChatGroupSendState;
  begin(request: CreateChatGroup, onSent: () => void): void;
  retry(): void;
  dismiss(): void;
};

const UNSAVED = "Not sent: this browser could not save the compare send first.";

function restored(pending: PendingGroup): ChatGroupSendState {
  if (pending.kind === "found") {
    return {
      kind: "failed",
      message: "A compare send is not finished. Retry sends it again with the same ids.",
      retryable: true,
    };
  }

  return pending.kind === "broken"
    ? { kind: "failed", message: "A saved compare send could not be read.", retryable: false }
    : { kind: "idle" };
}

export function useChatGroupSend(
  session: AppSession,
  conversationId: string,
): ChatGroupSendControls {
  const client = useQueryClient();
  const [saved] = useState(() => readPending(session.storage, conversationId));
  const [state, setState] = useState<ChatGroupSendState>(() => restored(saved));
  const request = useRef<CreateChatGroup | null>(saved.kind === "found" ? saved.request : null);

  async function post(body: CreateChatGroup, onSent: (() => void) | null): Promise<void> {
    setState({ kind: "sending" });

    const outcome = await postChatGroup(session.api, body);

    if (outcome.kind === "unauthorized") {
      session.reportUnauthorized();
    }

    const settled = nextSendState(outcome, session.environment.label);

    if (!settled.keepRequest) {
      clearPendingFor(session.storage, conversationId, body);
      request.current = null;
    }

    setState(settled.state);

    if (outcome.kind === "sent") {
      const envKey = session.environment.key;

      onSent?.();
      session.sync.reload(conversationId);
      await client.invalidateQueries({ queryKey: conversationsKey(envKey) });
      void client.invalidateQueries({ queryKey: envRootKey(envKey) });
    }
  }

  return {
    state,
    begin(body, onSent) {
      const kept = savePendingFor(session.storage, conversationId, body);

      if (kept.kind === "failed") {
        console.error("markhor: could not save the compare send before posting", kept.error);
        setState({ kind: "failed", message: UNSAVED, retryable: false });
        return;
      }

      request.current = body;
      void post(body, onSent);
    },
    retry() {
      if (request.current !== null) {
        void post(request.current, null);
      }
    },
    dismiss() {
      clearPending(session.storage, conversationId);

      if (request.current !== null) {
        clearPendingFor(session.storage, conversationId, request.current);
      }

      request.current = null;
      setState({ kind: "idle" });
    },
  };
}
