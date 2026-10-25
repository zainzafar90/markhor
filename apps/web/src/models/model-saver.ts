import type { QueryClient } from "@tanstack/react-query";

import type { ApiResult } from "../api/zenro-api.ts";
import type { ChatSettingsReply } from "../contract/chat-settings-contract.ts";
import type { ConversationSummary } from "../contract/conversation-contract.ts";
import { changeFailure, NO_CHANGE, type ModelChange } from "./model-change.ts";

export type SaveFailure = Exclude<ApiResult<ChatSettingsReply>, { kind: "ok" }>;

export type SaverDeps = {
  client: QueryClient;
  listKey: readonly unknown[];
  conversationId: string;
  save(model: string): Promise<ApiResult<ChatSettingsReply>>;
  onFailure(result: SaveFailure): void;
};

export type ModelSaver = {
  change(): ModelChange;
  subscribe(listener: () => void): () => void;
  choose(model: string, saved: string): void;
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

/* one save at a time; latest pick wins */
export function modelSaver(deps: SaverDeps): ModelSaver {
  const listeners = new Set<() => void>();
  let change: ModelChange = NO_CHANGE;
  let busy = false;
  let sending: string | null = null;
  let next: string | null = null;

  function set(value: ModelChange): void {
    change = value;
    listeners.forEach((listener) => listener());
  }

  async function sendOne(model: string): Promise<SaveFailure | null> {
    sending = model;
    /* an older list read must not land later */
    await deps.client.cancelQueries({ queryKey: deps.listKey });

    const result = await deps.save(model);

    sending = null;

    if (result.kind !== "ok") {
      deps.onFailure(result);
      return result;
    }

    deps.client.setQueryData<ConversationSummary[]>(deps.listKey, (chats) =>
      withModel(chats, deps.conversationId, result.value.default_model),
    );

    return null;
  }

  async function drain(): Promise<void> {
    let failure: SaveFailure | null = null;

    busy = true;

    while (next !== null) {
      const model = next;

      next = null;
      failure = await sendOne(model);
    }

    busy = false;
    /* reconcile: another client may have saved */
    void deps.client.invalidateQueries({ queryKey: deps.listKey });
    set(failure === null ? NO_CHANGE : changeFailure(failure));
  }

  return {
    change: () => change,
    subscribe(listener) {
      listeners.add(listener);

      return () => {
        listeners.delete(listener);
      };
    },
    choose(model, saved) {
      if (!busy && model === saved) {
        set(NO_CHANGE);
        return;
      }

      next = model === sending ? null : model;
      set({ kind: "saving", model });

      if (!busy) {
        void drain();
      }
    },
  };
}
