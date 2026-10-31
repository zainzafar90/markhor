import { QueryClient, QueryObserver } from "@tanstack/react-query";

import type { ApiResult } from "../api/markhor-api.ts";
import type { ChatSettingsReply } from "../contract/conversation/chat-settings-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { conversationsKey } from "../environments/env-query-keys.ts";
import type { SaverDeps } from "./model-saver-list.ts";

export type Reply = ApiResult<ChatSettingsReply>;

type Server = { model: string; revision: number };

type Read = { snapshot: Server; release(): void; fail(): void };

type Save = { model: string; expected: number; reply(value: Reply): void };

export const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

export async function settle(): Promise<void> {
  for (let round = 0; round < 5; round += 1) {
    await tick();
  }
}

function summary(server: Server): ConversationSummary {
  return {
    conversation_id: "chat",
    title: "t",
    status: "idle",
    last_activity_at: "2026-10-25T00:00:00Z",
    queue_paused_reason: null,
    harness: "claude",
    default_model: server.model,
    settings_revision: server.revision,
    permission_mode: "ask",
    plan: "off",
    effort: "default",
    attention: null,
    project_id: null,
    worktree_id: null,
    archived: false,
    output_seq: 0,
    marks: { seen_seq: 0, pinned: false, snooze: null },
  };
}

function okReply(server: Server): Reply {
  return {
    kind: "ok",
    status: 200,
    value: {
      environment_id: "env",
      replayed: false,
      conversation_id: "chat",
      subagents: "on",
      default_model: server.model,
      permission_mode: "ask",
      plan: "off",
      effort: "default",
      settings_revision: server.revision,
      uncached_reread: true,
    },
  };
}

export function rejected(status: number, error: "settings_conflict" | "invalid"): Reply {
  return {
    kind: "rejected",
    status,
    error: { environment_id: "env", error, message: error },
    retryAfterMs: null,
  };
}

export type Rig = {
  server: Server;
  reads: Read[];
  saves: Save[];
  client: QueryClient;
  listKey: readonly unknown[];
  deps: SaverDeps;
  cached(): Server | undefined;
  commit(model: string): Reply;
  releaseReads(): void;
  stop(): void;
};

/* real QueryClient; reads and saves resolve on cue */
export async function rig(initial: string, envKey: string): Promise<Rig> {
  const server: Server = { model: initial, revision: 0 };
  const reads: Read[] = [];
  const saves: Save[] = [];
  const listKey = conversationsKey(envKey);
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const observer = new QueryObserver<ConversationSummary[]>(client, {
    queryKey: listKey,
    queryFn: () => {
      const snapshot = { ...server };
      const read = Promise.withResolvers<ConversationSummary[]>();

      reads.push({
        snapshot,
        release: () => read.resolve([summary(snapshot)]),
        fail: () => read.reject(new Error("list read failed")),
      });

      return read.promise;
    },
  });
  const stop = observer.subscribe(() => undefined);
  const deps: SaverDeps = {
    client,
    listKey,
    conversationId: "chat",
    field: "default_model",
    save: (model, expected) => {
      const reply = Promise.withResolvers<Reply>();

      saves.push({ model, expected, reply: reply.resolve });

      return reply.promise;
    },
    onFailure: () => undefined,
  };

  await tick();
  reads.shift()?.release();
  await tick();

  const cached = (): Server | undefined => {
    const chat = client.getQueryData<ConversationSummary[]>(listKey)?.[0];

    return chat && { model: chat.default_model, revision: chat.settings_revision };
  };
  const commit = (model: string): Reply => {
    server.model = model;
    server.revision += 10;

    return okReply(server);
  };
  const releaseReads = (): void => {
    reads.splice(0).forEach((read) => read.release());
  };

  return { server, reads, saves, client, listKey, deps, cached, commit, releaseReads, stop };
}
