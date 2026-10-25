import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import type { ApiResult } from "../api/zenro-api.ts";
import type { ChatSettingsReply } from "../contract/chat-settings-contract.ts";
import type { ConversationSummary } from "../contract/conversation-contract.ts";
import { conversationsKey } from "../environments/env-query-keys.ts";
import { sendModel, shownModel } from "./model-change.ts";
import { modelSaver } from "./model-saver.ts";

const LIST_KEY = conversationsKey("test");

type Reply = ApiResult<ChatSettingsReply>;

function summary(model: string): ConversationSummary {
  return {
    conversation_id: "chat",
    title: "t",
    status: "idle",
    last_activity_at: "2026-10-25T00:00:00Z",
    queue_paused_reason: null,
    harness: "claude",
    default_model: model,
    attention: null,
    project_id: null,
    worktree_id: null,
    archived: false,
  };
}

function ok(model: string): Reply {
  return {
    kind: "ok",
    status: 200,
    value: {
      environment_id: "env",
      replayed: false,
      conversation_id: "chat",
      subagents: "on",
      default_model: model,
      uncached_reread: true,
    },
  };
}

const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

/* list reads return the server as it was */
async function rig(initial: string) {
  const state = { server: initial };
  const reads: { snapshot: string; release(): void }[] = [];
  const saves: { model: string; reply(value: Reply): void }[] = [];
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const observer = new QueryObserver<ConversationSummary[]>(client, {
    queryKey: LIST_KEY,
    queryFn: () => {
      const snapshot = state.server;
      const read = Promise.withResolvers<ConversationSummary[]>();

      reads.push({ snapshot, release: () => read.resolve([summary(snapshot)]) });

      return read.promise;
    },
  });
  const stop = observer.subscribe(() => undefined);
  const saver = modelSaver({
    client,
    listKey: LIST_KEY,
    conversationId: "chat",
    save: (model) => {
      const reply = Promise.withResolvers<Reply>();

      saves.push({ model, reply: reply.resolve });

      return reply.promise;
    },
    onFailure: () => undefined,
  });

  await tick();
  reads.shift()?.release();
  await tick();

  const cached = (): string | undefined =>
    client.getQueryData<ConversationSummary[]>(LIST_KEY)?.[0]?.default_model;

  return { state, reads, saves, client, saver, cached, stop };
}

test("a late own reply cannot hide another client's newer save", async () => {
  const { state, reads, saves, client, saver, cached, stop } = await rig("haiku");

  saver.choose("opus", "haiku");
  await tick();
  state.server = "opus";
  state.server = "sonnet";
  void client.invalidateQueries({ queryKey: LIST_KEY });
  await tick();
  reads.shift()?.release();
  await tick();
  saves[0]?.reply(ok("opus"));
  await tick();

  const saved = cached() ?? "";

  assert.equal(sendModel(saved, saver.change()), shownModel(saved, saver.change()));
  reads.forEach((read) => read.release());
  await tick();
  assert.equal(cached(), "sonnet", "reconciled with the server");
  assert.equal(sendModel(cached() ?? null, saver.change()), "sonnet");
  stop();
});

test("an older list read cannot overwrite a saved pick", async () => {
  const { state, reads, saves, client, saver, cached, stop } = await rig("haiku");

  void client.invalidateQueries({ queryKey: LIST_KEY });
  await tick();
  saver.choose("opus", "haiku");
  await tick();
  void client.invalidateQueries({ queryKey: LIST_KEY });
  await tick();
  state.server = "opus";
  saves[0]?.reply(ok("opus"));
  await tick();
  reads.forEach((read) => read.release());
  await tick();
  assert.equal(cached(), "opus");
  assert.deepEqual(
    reads.map((read) => read.snapshot),
    ["haiku", "haiku", "opus"],
    "stale reads were cancelled, not applied",
  );
  stop();
});

test("a second pick while saving is sent next and the latest wins", async () => {
  const { state, saves, saver, cached, stop } = await rig("haiku");

  saver.choose("opus", "haiku");
  await tick();
  saver.choose("fable", "haiku");
  saver.choose("sonnet", "haiku");
  assert.deepEqual(saver.change(), { kind: "saving", model: "sonnet" }, "shows the latest");
  state.server = "opus";
  saves[0]?.reply(ok("opus"));
  await tick();
  state.server = "sonnet";
  saves[1]?.reply(ok("sonnet"));
  await tick();
  assert.deepEqual(
    saves.map((save) => save.model),
    ["opus", "sonnet"],
  );
  assert.equal(cached(), "sonnet");
  assert.deepEqual(saver.change(), { kind: "idle" });
  stop();
});

test("re-picking the model in flight queues nothing", async () => {
  const { saves, saver, stop } = await rig("haiku");

  saver.choose("opus", "haiku");
  await tick();
  saver.choose("fable", "haiku");
  saver.choose("opus", "haiku");
  saves[0]?.reply(ok("opus"));
  await tick();
  assert.equal(saves.length, 1);
  stop();
});
