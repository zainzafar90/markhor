import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { createBlockIndex } from "./transcript-blocks.ts";

function reply(id: string, ordinal: number, text: string): Block {
  return {
    block_id: id,
    ordinal,
    command_id: "c",
    run_id: "r",
    kind: "assistant_text",
    text,
  };
}

test("a batch notifies each changed block, the order and any-listeners once", () => {
  const blocks = createBlockIndex();
  const calls = { first: 0, second: 0, order: 0, any: 0 };

  blocks.subscribeBlock("first", () => (calls.first += 1));
  blocks.subscribeBlock("second", () => (calls.second += 1));
  blocks.subscribeOrder(() => (calls.order += 1));
  blocks.subscribeAny(() => (calls.any += 1));

  blocks.batch(() => {
    blocks.upsert([reply("first", 1, "a")]);
    blocks.upsert([reply("first", 1, "ab"), reply("second", 2, "x")]);
    blocks.upsert([reply("first", 1, "abc")]);
  });

  assert.deepEqual(calls, { first: 1, second: 1, order: 1, any: 1 });
  assert.deepEqual(blocks.get("first"), reply("first", 1, "abc"));
  assert.deepEqual(blocks.order(), ["first", "second"]);
});

test("reads inside a batch see every earlier change, and listeners wait", () => {
  const blocks = createBlockIndex();
  let heard = 0;

  blocks.subscribeAny(() => (heard += 1));
  blocks.batch(() => {
    blocks.upsert([reply("first", 1, "a")]);
    assert.equal(blocks.get("first")?.block_id, "first");
    assert.equal(blocks.nextOrdinal(), 2);
    assert.equal(heard, 0);
  });
  assert.equal(heard, 1);
});

test("an upsert outside a batch still notifies at once", () => {
  const blocks = createBlockIndex();
  let heard = 0;

  blocks.subscribeBlock("first", () => (heard += 1));
  blocks.upsert([reply("first", 1, "a")]);
  blocks.upsert([reply("first", 1, "ab")]);
  assert.equal(heard, 2);
});

test("a batch that throws still tells listeners what changed", () => {
  const blocks = createBlockIndex();
  let heard = 0;

  blocks.subscribeBlock("first", () => (heard += 1));
  assert.throws(() =>
    blocks.batch(() => {
      blocks.upsert([reply("first", 1, "a")]);
      throw new Error("fold failed");
    }),
  );
  assert.equal(heard, 1);
});

test("batches nest and notify when the outermost ends", () => {
  const blocks = createBlockIndex();
  let heard = 0;

  blocks.subscribeBlock("first", () => (heard += 1));
  blocks.batch(() => {
    blocks.batch(() => blocks.upsert([reply("first", 1, "a")]));
    assert.equal(heard, 0);
  });
  assert.equal(heard, 1);
});
