import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { createFindStore } from "./find-store.ts";

function reply(ordinal: number, text: string): Block {
  return {
    block_id: `txt:${ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text,
  };
}

async function setup(text: string) {
  const blocks = createBlockIndex();

  blocks.replaceAll([reply(100, text)]);

  const find = createFindStore("chat", blocks, {
    api: {
      findInChat: async () => ({
        kind: "ok",
        status: 200,
        value: {
          environment_id: "env",
          query: "queue",
          ordinals: [],
          counts: [],
          newest_ordinal: 100,
          truncated: false,
        },
      }),
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 0,
  });

  find.open();
  find.setQuery("queue");
  await new Promise((resolve) => setTimeout(resolve, 0));

  return { blocks, find };
}

test("the first streamed match becomes selectable without scrolling during recount", async () => {
  const { blocks, find } = await setup("waiting");

  blocks.upsert([reply(100, "queue")]);
  await Promise.resolve();

  assert.equal(find.view().list.total, 1);
  assert.equal(find.view().index, 0);
  assert.deepEqual(find.view().current, { ordinal: 100, k: 0 });
  assert.equal(find.target(), null);
  find.step(1);
  assert.deepEqual(find.target(), { ordinal: 100, k: 0, token: 1 });
  find.dispose();
});

test("removing the selected occurrence rebases it before the next step", async () => {
  const { blocks, find } = await setup("queue queue queue");

  find.step(1);
  find.step(1);
  find.step(1);
  blocks.upsert([reply(100, "queue")]);
  await Promise.resolve();

  assert.deepEqual(find.view().current, { ordinal: 100, k: 0 });
  assert.equal(find.view().index, 0);
  find.step(1);
  assert.deepEqual(find.target(), { ordinal: 100, k: 0, token: 4 });
  find.dispose();
});

test("a vanished current block selects the next remaining match without a reveal", async () => {
  const { blocks, find } = await setup("queue");

  find.step(1);
  blocks.upsert([reply(100, "gone"), reply(101, "queue")]);
  await Promise.resolve();

  assert.deepEqual(find.view().current, { ordinal: 101, k: 0 });
  assert.equal(find.target(), null);
  find.step(1);
  assert.deepEqual(find.target(), { ordinal: 101, k: 0, token: 2 });
  find.dispose();
});

test("dropping the final missing match clears its navigation target", async () => {
  const { find } = await setup("queue");

  find.step(1);
  find.drop(100);
  assert.equal(find.view().list.total, 0);
  assert.equal(find.view().current, null);
  assert.equal(find.target(), null);
  find.dispose();
});
