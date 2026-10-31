import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { recallStep, sentPrompts, stepBack, stepForward, stillRecalled } from "./prompt-history.ts";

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

test("history comes from the chat's own user messages, repeats in a row once", () => {
  const blocks = [
    user("first", 1),
    reply("ok", 2),
    user("again", 3),
    user("again", 4),
    user(" ", 5),
  ];

  assert.deepEqual(sentPrompts(blocks), [
    { id: "b1", text: "first" },
    { id: "b4", text: "again" },
  ]);
});

const prompts = [
  { id: "b1", text: "first" },
  { id: "b2", text: "second" },
  { id: "b3", text: "third" },
];

test("up walks back from the newest and stops at the oldest", () => {
  const newest = stepBack(prompts, null);

  assert.deepEqual(newest, { kind: "show", cursor: { id: "b3", shown: "third" } });
  assert.deepEqual(stepBack(prompts, { id: "b1", shown: "first" }), { kind: "stay" });
});

test("down walks forward and past the newest clears the box", () => {
  assert.deepEqual(stepForward(prompts, { id: "b2", shown: "second" }), {
    kind: "show",
    cursor: { id: "b3", shown: "third" },
  });
  assert.deepEqual(stepForward(prompts, { id: "b3", shown: "third" }), { kind: "clear" });
  assert.deepEqual(stepForward(prompts, null), { kind: "stay" });
});

test("an empty chat has nothing to recall", () => {
  assert.deepEqual(stepBack([], null), { kind: "stay" });
});

test("older prompts loading in do not move a recalled prompt's place", () => {
  const older = [{ id: "b0", text: "zeroth" }, ...prompts];
  const cursor = { id: "b3", shown: "third" };

  assert.deepEqual(stepBack(older, cursor), {
    kind: "show",
    cursor: { id: "b2", shown: "second" },
  });
});

test("a pending question blocks recall from every entry point", () => {
  assert.deepEqual(recallStep(prompts, null, "back", true), { kind: "stay" });
  assert.deepEqual(recallStep(prompts, { id: "b2", shown: "second" }, "forward", true), {
    kind: "stay",
  });
  assert.deepEqual(recallStep(prompts, null, "back", false), {
    kind: "show",
    cursor: { id: "b3", shown: "third" },
  });
});

test("any edit to a recalled prompt leaves history mode", () => {
  const cursor = { id: "b2", shown: "second" };

  assert.equal(stillRecalled(cursor, "second"), cursor);
  assert.equal(stillRecalled(cursor, "second!"), null);
  assert.equal(stillRecalled(stillRecalled(cursor, "second!"), "second"), null);
});
