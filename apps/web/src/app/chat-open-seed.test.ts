import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import { readBlockPage } from "../contract/run/block-contract.ts";
import { createTranscriptStore } from "../transcript/store/transcript-store.ts";
import type { TodoListReply } from "../contract/run/todo-contract.ts";
import type { ImportStatusReply } from "../contract/transfer/session-import-contract.ts";
import { importStatusKey, todosKey } from "../environments/env-query-keys.ts";
import { seedChatOpen } from "./chat-open-seed.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);
const OPEN = readBlockPage(
  JSON.parse(readFileSync(new URL("block-page-chat-open.json", FIXTURES), "utf8")),
);
const CHAT = "01920000-0000-7000-8000-00000000c001";

test("a chat-open page fills the import and todo caches without a request", () => {
  const client = new QueryClient();

  seedChatOpen(client, "env", CHAT, OPEN);

  const todos = client.getQueryData<TodoListReply>(todosKey("env", CHAT));
  const status = client.getQueryData<ImportStatusReply>(importStatusKey("env", CHAT));

  assert.equal(todos?.items.length, 2);
  assert.equal(status?.import?.skipped, 299);
});

test("a page without an import still says the chat was born in Markhor", () => {
  const client = new QueryClient();
  const { import: _dropped, ...born } = OPEN;

  seedChatOpen(client, "env", CHAT, born);

  assert.equal(client.getQueryData<ImportStatusReply>(importStatusKey("env", CHAT))?.import, null);
});

test("an event's newer list survives an older page", () => {
  const client = new QueryClient();
  const newer: TodoListReply = {
    environment_id: OPEN.environment_id,
    conversation_id: CHAT,
    seq: 99,
    items: [],
    explanation: null,
  };

  client.setQueryData(todosKey("env", CHAT), newer);
  seedChatOpen(client, "env", CHAT, OPEN);

  assert.equal(client.getQueryData<TodoListReply>(todosKey("env", CHAT)), newer);
});

test("a page from a server that sends neither leaves the caches alone", () => {
  const client = new QueryClient();
  const { todos: _todos, import: _import, ...old } = OPEN;

  seedChatOpen(client, "env", CHAT, old);

  assert.equal(client.getQueryData(todosKey("env", CHAT)), undefined);
  assert.equal(client.getQueryData(importStatusKey("env", CHAT)), undefined);
});

test("the newest page reaches the seeding hook before the chat is ready", async () => {
  const seen: string[] = [];
  const store = createTranscriptStore("c", {
    getBlocks: async () => ({ kind: "ok", status: 200, value: OPEN }),
    onUnauthorized: () => assert.fail("unexpected 401"),
    onNewestPage: (id) => seen.push(`${id}:${store.phase().kind}`),
  });

  await store.load();

  assert.deepEqual(seen, ["c:loading"]);
  assert.equal(store.phase().kind, "ready");
});

test("a history page does not seed", async () => {
  const seen: string[] = [];
  const store = createTranscriptStore("c", {
    getBlocks: async () => ({ kind: "ok", status: 200, value: OPEN }),
    onUnauthorized: () => assert.fail("unexpected 401"),
    onNewestPage: (id) => seen.push(id),
  });

  await store.loadAround(1);

  assert.deepEqual(seen, []);
});
