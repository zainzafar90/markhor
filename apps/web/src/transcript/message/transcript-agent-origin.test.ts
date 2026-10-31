import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { chat } from "../../conversations/sidebar-groups-fixture.ts";
import { isOpeningMessage, originHint } from "./transcript-agent-origin.ts";

const NOTHING = { hasOlder: false };

function user(id: string): Block {
  return {
    block_id: id,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "user_text",
    status: "completed",
    text: "hello",
    recovery: null,
  };
}

function note(id: string): Block {
  return {
    block_id: id,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text: "hi",
  };
}

function lookup(...blocks: Block[]): (id: string) => Block | undefined {
  return (id) => blocks.find((block) => block.block_id === id);
}

test("the first user message of a fully loaded chat is the opening message", () => {
  const get = lookup(user("u1"), note("a1"), user("u2"));

  assert.equal(isOpeningMessage(["u1", "a1", "u2"], get, NOTHING, "u1"), true);
  assert.equal(isOpeningMessage(["u1", "a1", "u2"], get, NOTHING, "u2"), false);
});

test("a later user message is not tagged just because an assistant block comes first", () => {
  const get = lookup(note("a1"), user("u1"));

  assert.equal(isOpeningMessage(["a1", "u1"], get, NOTHING, "u1"), true);
});

test("with older history unloaded no message is called the opening one", () => {
  const get = lookup(user("u1"));

  assert.equal(isOpeningMessage(["u1"], get, { hasOlder: true }, "u1"), false);
});

test("a user message not loaded yet is not the opening message", () => {
  assert.equal(isOpeningMessage(["u1"], lookup(), NOTHING, "u1"), false);
});

test("the origin hint names the parent chat when it is listed", () => {
  const parent = { ...chat("p1", null, "2026-10-24T11:00:00Z"), title: "Flaky queue test" };

  assert.equal(originHint("p1", [parent]), "started by Flaky queue test");
});

test("the origin hint says an agent when the parent is not listed", () => {
  assert.equal(originHint("gone", []), "started by an agent");
});
