import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/block-contract.ts";
import { sentPrompts, stepBack, stepForward, stillRecalled } from "./prompt-history.ts";

function user(text: string, ordinal: number): Block {
  return {
    block_id: `b${ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "user_text",
    text,
    status: "completed",
    recovery: null,
  };
}

function reply(text: string, ordinal: number): Block {
  return {
    block_id: `a${ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text,
  };
}

const prompts = ["first", "second", "third"];

test("history comes from the chat's own user messages, repeats in a row once", () => {
  const blocks = [
    user("first", 1),
    reply("ok", 2),
    user("again", 3),
    user("again", 4),
    user(" ", 5),
  ];

  assert.deepEqual(sentPrompts(blocks), ["first", "again"]);
});

test("up walks back from the newest and stops at the oldest", () => {
  const newest = stepBack(prompts, null);

  assert.deepEqual(newest, { kind: "show", cursor: { index: 2, shown: "third" } });
  assert.deepEqual(stepBack(prompts, { index: 0, shown: "first" }), { kind: "stay" });
});

test("down walks forward and past the newest clears the box", () => {
  assert.deepEqual(stepForward(prompts, { index: 1, shown: "second" }), {
    kind: "show",
    cursor: { index: 2, shown: "third" },
  });
  assert.deepEqual(stepForward(prompts, { index: 2, shown: "third" }), { kind: "clear" });
  assert.deepEqual(stepForward(prompts, null), { kind: "stay" });
});

test("an empty chat has nothing to recall", () => {
  assert.deepEqual(stepBack([], null), { kind: "stay" });
});

test("any edit to a recalled prompt leaves history mode", () => {
  const cursor = { index: 1, shown: "second" };

  assert.equal(stillRecalled(cursor, "second"), cursor);
  assert.equal(stillRecalled(cursor, "second!"), null);
});
