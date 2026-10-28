import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/block-contract.ts";
import {
  lastExchange,
  peekStep,
  peekTop,
  PEEK_CLOSE_MS,
  PEEK_OPEN_MS,
  type PeekEvent,
  type PeekState,
} from "./deck-peek-model.ts";

function run(events: PeekEvent[]): { state: PeekState; timer: number | null } {
  let state: PeekState = { kind: "closed" };
  let timer: number | null = null;

  for (const event of events) {
    ({ state, timer } = peekStep(state, event));
  }

  return { state, timer };
}

test("hovering a card waits 400 ms, then opens", () => {
  const first = run([{ type: "enter", id: "a" }]);

  assert.equal(first.timer, PEEK_OPEN_MS);
  assert.equal(first.state.kind, "pending");
  assert.deepEqual(run([{ type: "enter", id: "a" }, { type: "timer" }]).state, {
    kind: "open",
    id: "a",
    via: "hover",
    leaving: false,
  });
});

test("leaving before 400 ms cancels", () => {
  const result = run([{ type: "enter", id: "a" }, { type: "leave" }]);

  assert.equal(result.state.kind, "closed");
  assert.equal(result.timer, null);
});

test("leaving an open peek closes after 300 ms unless re-entered", () => {
  const open: PeekEvent[] = [{ type: "enter", id: "a" }, { type: "timer" }, { type: "leave" }];

  assert.equal(run(open).timer, PEEK_CLOSE_MS);
  assert.equal(run([...open, { type: "timer" }]).state.kind, "closed");
  assert.equal(run([...open, { type: "enter", id: "a" }, { type: "timer" }]).state.kind, "open");
});

test("a key-opened peek ignores hover and stays until closed", () => {
  const opened: PeekEvent[] = [{ type: "key", id: "a" }, { type: "leave" }, { type: "timer" }];

  assert.equal(run(opened).state.kind, "open");
  assert.equal(run([...opened, { type: "enter", id: "b" }]).state.kind, "open");
  assert.equal(run([...opened, { type: "close" }]).state.kind, "closed");
});

test("peek top stays inside the window", () => {
  assert.equal(peekTop(100, 900, 400), 100);
  assert.equal(peekTop(700, 900, 400), 492);
  assert.equal(peekTop(-20, 900, 400), 8);
});

function userBlock(ordinal: number, text: string): Block {
  return {
    block_id: `u${ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "user_text",
    text,
    status: "completed",
    recovery: null,
  };
}

function agentBlock(ordinal: number, text: string): Block {
  return {
    block_id: `a${ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text,
  };
}

test("last exchange takes the newest user and agent text", () => {
  const blocks = [userBlock(1, "old"), userBlock(3, "new"), agentBlock(2, "ok")];

  assert.deepEqual(lastExchange(blocks), { user: "new", agent: "ok" });
  assert.deepEqual(lastExchange([]), { user: null, agent: null });
});
