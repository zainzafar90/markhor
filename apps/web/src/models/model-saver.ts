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
  save(model: string, expectedRevision: number): Promise<ApiResult<ChatSettingsReply>>;
  onFailure(result: SaveFailure): void;
};

export type ModelSaver = {
  change(): ModelChange;
  subscribe(listener: () => void): () => void;
  choose(model: string): void;
};

type Observed = { model: string; revision: number };

const NOT_LOADED: ModelChange = {
  kind: "failed",
  message: "Model not changed: the chat list has not loaded.",
};

/* persistence_failed: the write may have committed */
function isUnknown(result: SaveFailure): boolean {
  return result.kind === "unknown" || result.error.error === "persistence_failed";
}

function observed(deps: SaverDeps): Observed | null {
  const chat = deps.client
    .getQueryData<ConversationSummary[]>(deps.listKey)
    ?.find((each) => each.conversation_id === deps.conversationId);

  return chat === undefined
    ? null
    : { model: chat.default_model, revision: chat.settings_revision };
}

/* a reply never replaces a newer observation */
function apply(deps: SaverDeps, reply: ChatSettingsReply): void {
  deps.client.setQueryData<ConversationSummary[]>(deps.listKey, (chats) =>
    chats?.map((chat) =>
      chat.conversation_id === reply.conversation_id &&
      chat.settings_revision < reply.settings_revision
        ? {
            ...chat,
            default_model: reply.default_model,
            settings_revision: reply.settings_revision,
          }
        : chat,
    ),
  );
  /* also cancels list reads older than the write */
  void deps.client.invalidateQueries({ queryKey: deps.listKey, exact: true });
}

/* true only once a fresh list read landed */
async function reread(deps: SaverDeps): Promise<boolean> {
  const before = deps.client.getQueryState(deps.listKey)?.dataUpdateCount ?? 0;

  await deps.client.refetchQueries({ queryKey: deps.listKey, exact: true });

  const after = deps.client.getQueryState(deps.listKey);

  return after?.status === "success" && after.dataUpdateCount > before;
}

/* one write at a time; an unknown outcome pauses writes */
export function modelSaver(read: () => SaverDeps): ModelSaver {
  const listeners = new Set<() => void>();
  let change: ModelChange = NO_CHANGE;
  let next: string | null = null;
  let busy = false;
  let unresolved: SaveFailure | null = null;

  function set(value: ModelChange): void {
    change = value;
    listeners.forEach((listener) => listener());
  }

  async function step(deps: SaverDeps): Promise<ModelChange | null> {
    if (unresolved !== null) {
      if (!(await reread(deps))) {
        return changeFailure(unresolved);
      }

      unresolved = null;
      return null;
    }

    const seen = observed(deps);
    const model = next;

    next = null;

    if (seen === null) {
      return NOT_LOADED;
    }

    if (model === null || model === seen.model) {
      return null;
    }

    const result = await deps.save(model, seen.revision);

    if (result.kind === "ok") {
      apply(deps, result.value);
      return null;
    }

    deps.onFailure(result);

    if (isUnknown(result)) {
      unresolved = result;
      return null;
    }

    next = null;
    await reread(deps);

    /* a pick made after the rejection still counts */
    return next === null ? changeFailure(result) : null;
  }

  async function pump(): Promise<void> {
    let outcome: ModelChange = NO_CHANGE;

    busy = true;

    while (next !== null || unresolved !== null) {
      const stopped = await step(read());

      if (stopped !== null) {
        outcome = stopped;
        next = null;
        break;
      }
    }

    busy = false;
    set(outcome);
  }

  return {
    change: () => change,
    subscribe(listener) {
      listeners.add(listener);

      return () => {
        listeners.delete(listener);
      };
    },
    choose(model) {
      const idle = !busy && unresolved === null;

      if (idle && observed(read())?.model === model) {
        set(NO_CHANGE);
        return;
      }

      next = model;
      set({ kind: "saving", model });

      if (!busy) {
        void pump();
      }
    },
  };
}
