import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { Block } from "../contract/run/block-contract.ts";
import type { ChatFindResults } from "../contract/conversation/chat-find-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { createFindStore } from "./find-store.ts";

const ENV = "01920000-0000-7000-8000-00000000e001";
const LOST: ApiResult<never> = { kind: "unknown", reason: "network error" };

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

function setup(answers: ApiResult<ChatFindResults>[]) {
  const blocks = createBlockIndex();
  const asked: string[] = [];
  const find = createFindStore("chat", blocks, {
    api: {
      findInChat: async (_id, q) => {
        asked.push(q);
        return answers.shift() ?? LOST;
      },
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 0,
  });

  blocks.replaceAll([reply(90, "old queue"), reply(100, "queue and queue")]);
  find.open();

  return { blocks, find, asked };
}

/* enough task turns for debounce, fetch, retry and recount */
async function settle(): Promise<void> {
  for (let turn = 0; turn < 20; turn += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
}

test("the count covers the whole chat, and next starts from the viewport", async () => {
  const { find, asked } = setup([found([10, 50, 100], [1, 2, 2], 100)]);

  find.setViewportStart(() => ({ ordinal: 40, skip: 0 }));
  find.setQuery("  Queue ");
  assert.deepEqual(find.view().status, { kind: "searching", loaded: 0 });
  assert.equal(find.view().list.total, 0, "the list waits for the server");
  await settle();

  assert.deepEqual(asked, ["Queue"]);
  assert.equal(find.view().list.total, 5);
  assert.equal(find.view().index, 1, "first match at or after the viewport");
  assert.equal(find.target(), null, "typing never scrolls");

  find.step(1);
  assert.deepEqual(find.target(), { ordinal: 50, k: 0, token: 1 }, "first Enter shows it");
  find.step(1);
  find.step(1);
  find.step(1);
  find.step(1);
  assert.deepEqual(find.target(), { ordinal: 10, k: 0, token: 5 }, "wraps to the top");
  find.step(-1);
  assert.equal(find.view().index, 4, "and back to the bottom");
});

test("streamed text from the newest block up is counted here, and the current match stays", async () => {
  const { blocks, find } = setup([found([10, 100], [1, 2], 100)]);

  find.setQuery("queue");
  await settle();
  find.step(1);

  const before = find.view().current;

  blocks.upsert([reply(100, "queue and queue and queue"), reply(101, "a new queue")]);
  await settle();

  assert.equal(find.view().list.total, 5);
  assert.deepEqual(find.view().current, before);
});

test("an unreachable server is retried once, then loaded rows are searched", async () => {
  const { find, asked } = setup([LOST, LOST]);

  find.setQuery("queue");
  await settle();

  assert.equal(asked.length, 2);
  assert.equal(find.view().status.kind, "loaded-only");
  assert.equal(find.view().list.total, 3);
});

test("a rejected query says so and matches nothing", async () => {
  const { find } = setup([
    {
      kind: "rejected",
      status: 400,
      error: { environment_id: ENV, error: "invalid", message: "q must be 1 to 200 characters" },
      retryAfterMs: null,
    },
  ]);

  find.setQuery("queue");
  await settle();

  assert.deepEqual(find.view().status, {
    kind: "rejected",
    message: "That wasn't accepted: q must be 1 to 200 characters.",
  });
  assert.equal(find.view().list.total, 0);
});

test("symbols only, or an over-long paste, are handled without a request", async () => {
  const { find, asked } = setup([]);

  find.setQuery("**");
  await settle();
  assert.equal(find.view().status.kind, "empty");
  assert.equal(asked.length, 0);

  find.setQuery("x".repeat(250));
  assert.equal(find.view().cut, true);
  assert.equal([...find.view().query].length, 200);
});

test("a block gone from the server is skipped and the count fixed", async () => {
  const { find } = setup([found([10, 50, 100], [1, 2, 2], 100)]);

  find.setQuery("queue");
  await settle();
  find.step(1);
  find.drop(10);

  assert.equal(find.view().list.total, 4);
  assert.equal(find.target()?.ordinal, 50);
});

test("closing clears the query and ignores late replies", async () => {
  const { find } = setup([found([10], [1], 100)]);

  find.setQuery("queue");
  find.close();
  await settle();

  assert.equal(find.view().open, false);
  assert.equal(find.view().query, "");
});

test("rewind removes loaded cached matches immediately and refreshes unseen matches", async () => {
  const { blocks, find, asked } = setup([
    found([10, 90, 100], [1, 1, 2], 100),
    found([], [], 100),
    found([10, 90, 100], [1, 1, 2], 100),
  ]);

  find.setQuery("queue");
  await settle();
  blocks.upsert([90, 100].map((ordinal) => ({ ...reply(ordinal, "queue"), rewound: "cut" })));
  await Promise.resolve();

  assert.deepEqual(
    find.view().list.ordinals,
    [10],
    "hidden loaded blocks override old server counts",
  );
  await settle();
  assert.equal(find.view().list.total, 0, "the refresh removes hidden unloaded blocks too");
  blocks.upsert([reply(90, "old queue"), reply(100, "queue and queue")]);
  await settle();
  assert.equal(find.view().list.total, 4);
  assert.equal(asked.length, 3, "undo refreshes the server matches too");
  find.dispose();
});
