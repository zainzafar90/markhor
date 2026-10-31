import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { Block } from "../contract/run/block-contract.ts";
import type { ChatFindResults } from "../contract/conversation/chat-find-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { createFindStore } from "./find-store.ts";

function reply(ordinal: number, text: string): Block {
  return {
    block_id: `txt:r:${ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text,
  };
}

const ANSWER: ApiResult<ChatFindResults> = {
  kind: "ok",
  status: 200,
  value: {
    environment_id: "01920000-0000-7000-8000-00000000e001",
    query: "queue",
    ordinals: [90, 100],
    counts: [1, 2],
    newest_ordinal: 100,
    truncated: false,
  },
};

const wait = (ms: number): Promise<unknown> => new Promise((resolve) => setTimeout(resolve, ms));

test("loaded rows are counted once, after a short pause, before the request leaves", async () => {
  const blocks = createBlockIndex();
  const answers = Promise.withResolvers<ApiResult<ChatFindResults>>();
  const sent: string[] = [];
  const find = createFindStore("chat", blocks, {
    api: {
      findInChat: (_id, query) => {
        sent.push(query);

        return answers.promise;
      },
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 120,
  });

  blocks.replaceAll([reply(90, "old queue"), reply(100, "queue and queue")]);
  find.open();
  find.setQuery("q");
  find.setQuery("queue");
  assert.deepEqual(find.view().status, { kind: "searching", loaded: 0 });

  await wait(60);
  assert.deepEqual(find.view().status, { kind: "searching", loaded: 3 });
  assert.deepEqual(sent, []);

  await wait(120);
  assert.deepEqual(sent, ["queue"]);

  answers.resolve(ANSWER);
  await wait(10);
  assert.equal(find.view().status.kind, "ready");
  find.dispose();
});

test("a new key before the pause ends discards the pending count", async () => {
  const blocks = createBlockIndex();
  const find = createFindStore("chat", blocks, {
    api: { findInChat: () => new Promise(() => {}) },
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 120,
  });

  blocks.replaceAll([reply(100, "queue and queue")]);
  find.open();
  find.setQuery("que");
  await wait(5);
  find.setQuery("queue");
  await wait(10);
  assert.deepEqual(find.view().status, { kind: "searching", loaded: 0 });
  await wait(40);
  assert.deepEqual(find.view().status, { kind: "searching", loaded: 2 });
  find.dispose();
});

test("one letter is not counted ahead of the server", async () => {
  const blocks = createBlockIndex();
  const find = createFindStore("chat", blocks, {
    api: { findInChat: () => new Promise(() => {}) },
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 120,
  });

  blocks.replaceAll([reply(100, "queue and queue")]);
  find.open();
  find.setQuery("q");
  await wait(60);
  assert.deepEqual(find.view().status, { kind: "searching", loaded: 0 });
  find.dispose();
});
