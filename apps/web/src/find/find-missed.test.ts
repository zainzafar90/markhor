import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import type { ChatFindResults } from "../contract/conversation/chat-find-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { createFindStore } from "./find-store.ts";

const ENV = "01920000-0000-7000-8000-00000000e001";

function found(ordinals: number[], counts: number[], newest: number): ApiResult<ChatFindResults> {
  const value = {
    environment_id: ENV,
    query: "q",
    ordinals,
    counts,
    newest_ordinal: newest,
    truncated: false,
  };

  return { kind: "ok", status: 200, value };
}

async function settle(): Promise<void> {
  for (let turn = 0; turn < 20; turn += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
}

test("events missed in an older window refresh the server count once per burst", async () => {
  const answers = [found([10], [1], 100), found([10, 120], [1, 2], 120)];
  const asked: string[] = [];
  const listeners = new Set<() => void>();
  const find = createFindStore("chat", createBlockIndex(), {
    api: {
      findInChat: async (_id, q) => {
        asked.push(q);
        return answers.shift() ?? found([], [], 0);
      },
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 0,
    missed: {
      watch: (listener) => {
        listeners.add(listener);
        return () => listeners.delete(listener);
      },
      refreshMs: 5,
    },
  });

  find.open();
  find.setQuery("queue");
  await settle();
  assert.equal(find.view().list.total, 1);

  listeners.forEach((listener) => listener());
  listeners.forEach((listener) => listener());
  await settle();

  assert.deepEqual(asked, ["queue", "queue"]);
  assert.equal(find.view().list.total, 3);

  find.close();
  assert.equal(listeners.size, 0, "closing stops watching");
});
