import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/zenro-api.ts";
import type { Block } from "../contract/block-contract.ts";
import type { ChatFindResults } from "../contract/chat-find-contract.ts";
import { createBlockIndex } from "../transcript/transcript-blocks.ts";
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

test("loaded rows are counted once, when the request leaves, not on each keystroke", async () => {
  const blocks = createBlockIndex();
  let release: (answer: ApiResult<ChatFindResults>) => void = () => {};
  const find = createFindStore("chat", blocks, {
    api: { findInChat: () => new Promise((resolve) => (release = resolve)) },
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 5,
  });

  blocks.replaceAll([reply(90, "old queue"), reply(100, "queue and queue")]);
  find.open();
  find.setQuery("q");
  find.setQuery("queue");
  assert.deepEqual(find.view().status, { kind: "searching", loaded: 0 });

  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.deepEqual(find.view().status, { kind: "searching", loaded: 3 });

  release(ANSWER);
  await new Promise((resolve) => setTimeout(resolve, 10));
  assert.equal(find.view().status.kind, "ready");
  find.dispose();
});
