import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { ChatFindResults } from "../contract/conversation/chat-find-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { createFindStore } from "./find-store.ts";

const ENV = "01920000-0000-7000-8000-00000000e001";

function found(): ApiResult<ChatFindResults> {
  const value = {
    environment_id: ENV,
    query: "q",
    ordinals: [10, 20],
    counts: [1, 1],
    newest_ordinal: 20,
    truncated: false,
  };

  return { kind: "ok", status: 200, value };
}

const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

test("editing the query drops the old matches so Enter cannot step through them", async () => {
  let answers: Promise<ApiResult<ChatFindResults>>[] = [Promise.resolve(found())];
  const find = createFindStore("chat", createBlockIndex(), {
    api: { findInChat: () => answers.shift() ?? new Promise(() => {}) },
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 0,
  });

  find.open();
  find.setQuery("first");

  for (let turn = 0; turn < 10; turn += 1) {
    await tick();
  }

  find.step(1);
  assert.notEqual(find.target(), null, "the first query stepped");

  answers = [];
  find.setQuery("second");
  find.step(1);

  assert.equal(find.target(), null);
  assert.equal(find.view().current, null);
  assert.equal(find.view().list.total, 0);
  find.dispose();
});

test("Enter pressed while searching reveals the first match when it lands", async () => {
  const pending: { release?: (result: ApiResult<ChatFindResults>) => void } = {};
  const find = createFindStore("chat", createBlockIndex(), {
    api: { findInChat: () => new Promise((resolve) => (pending.release = resolve)) },
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 0,
  });

  find.open();
  find.setQuery("first");
  await tick();
  find.step(1);
  assert.equal(find.target(), null);

  pending.release?.(found());

  for (let turn = 0; turn < 10; turn += 1) {
    await tick();
  }

  assert.equal(find.target()?.ordinal, 10);
  find.dispose();
});
