import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { ConversationSummary } from "../contract/conversation-contract.ts";
import { conversationsKey } from "../environments/env-query-keys.ts";
import { changeFailure, NO_CHANGE, shownModel, type ModelChange } from "./model-change.ts";

export type ChatModel = {
  shown: string;
  change: ModelChange;
  choose(model: string): void;
};

function withModel(
  chats: ConversationSummary[] | undefined,
  conversationId: string,
  model: string,
): ConversationSummary[] | undefined {
  return chats?.map((chat) =>
    chat.conversation_id === conversationId ? { ...chat, default_model: model } : chat,
  );
}

/* saved comes from the list; picks show at once */
export function useChatModel(conversationId: string, saved: string): ChatModel {
  const session = useAppSession();
  const queryClient = useQueryClient();
  const [change, setChange] = useState<ModelChange>(NO_CHANGE);
  const listKey = conversationsKey(session.environment.key);

  async function save(model: string): Promise<void> {
    const result = await session.api.changeSettings(conversationId, {
      subagents: null,
      default_model: model,
    });

    if (result.kind === "ok") {
      queryClient.setQueryData<ConversationSummary[]>(listKey, (chats) =>
        withModel(chats, conversationId, result.value.default_model),
      );
      setChange(NO_CHANGE);
      return;
    }

    if (result.kind === "rejected" && result.status === 401) {
      session.reportUnauthorized();
    }

    console.error("zenro: chat model change failed", { conversationId, kind: result.kind });
    setChange(changeFailure(result));
    void queryClient.invalidateQueries({ queryKey: listKey });
  }

  return {
    shown: shownModel(saved, change),
    change,
    choose(model) {
      if (change.kind === "saving") {
        return;
      }

      if (model === saved) {
        setChange(NO_CHANGE);
        return;
      }

      setChange({ kind: "saving", model });
      void save(model);
    },
  };
}
