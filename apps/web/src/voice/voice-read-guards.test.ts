import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { watchReading } from "./voice-read-guards.ts";

const RUN = "00000000-0000-7000-8000-000000000001";

function user(id: string, ordinal: number): Block {
  return {
    block_id: id,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "user_text",
    text: "hi",
    status: "completed",
    recovery: null,
  };
}

function setup(chatOnScreen: string | null = "c1") {
  const target = new EventTarget();
  const blocks = createBlockIndex();
  let stops = 0;
  let screen = chatOnScreen;

  blocks.upsert([user("u1", 1)]);

  const off = watchReading({
    owner: { conversationId: "c1", runId: RUN },
    blocks,
    target,
    chatOnScreen: () => screen,
    stop: () => (stops += 1),
  });

  return { target, blocks, stops: () => stops, off, move: (id: string | null) => (screen = id) };
}

function key(target: EventTarget, name: string): void {
  target.dispatchEvent(Object.assign(new Event("keydown"), { key: name }));
}

test("Escape stops the reading", () => {
  const { target, stops } = setup();

  key(target, "Escape");
  assert.equal(stops(), 1);
});

test("other keys do not stop the reading", () => {
  const { target, stops } = setup();

  key(target, "a");
  key(target, "Enter");
  assert.equal(stops(), 0);
});

test("Escape already handled by a menu leaves the reading alone", () => {
  const { target, stops } = setup();
  const event = Object.assign(new Event("keydown", { cancelable: true }), { key: "Escape" });

  event.preventDefault();
  target.dispatchEvent(event);

  assert.equal(stops(), 0);
});

test("Escape in a native dialog belongs to the dialog before its cancel event", () => {
  const { target, stops } = setup();
  const event = Object.assign(new Event("keydown"), { key: "Escape" });
  const inside = { closest: (selector: string) => (selector.includes("dialog[open]") ? {} : null) };

  Object.defineProperty(event, "target", { value: inside });
  target.dispatchEvent(event);

  assert.equal(stops(), 0);
});

test("Escape inside a terminal belongs to the terminal and keeps reading", () => {
  const { target, stops } = setup();
  const inside = Object.assign(new EventTarget(), {
    closest: (selector: string) => (selector.includes(".terminal-surface") ? {} : null),
  });
  const event = Object.assign(new Event("keydown"), { key: "Escape" });

  Object.defineProperty(event, "target", { value: inside });
  target.dispatchEvent(event);
  assert.equal(stops(), 0);
});

test("leaving the chat stops the reading", () => {
  const { target, stops, move } = setup();

  move("c2");
  target.dispatchEvent(new Event("popstate"));
  assert.equal(stops(), 1);
});

test("opening another view instead of the chat stops the reading", () => {
  const { target, stops, move } = setup();

  move(null);
  target.dispatchEvent(new Event("popstate"));
  assert.equal(stops(), 1);
});

test("a navigation that keeps the same chat open does not stop the reading", () => {
  const { target, stops } = setup();

  target.dispatchEvent(new Event("popstate"));
  assert.equal(stops(), 0);
});

test("a new send in the chat stops the reading", () => {
  const { blocks, stops } = setup();

  blocks.upsert([user("u2", 2)]);
  assert.equal(stops(), 1);
});

test("a reply arriving does not cut in on the reading", () => {
  const { blocks, stops } = setup();

  blocks.upsert([
    {
      block_id: "a2",
      ordinal: 5,
      command_id: null,
      run_id: RUN,
      kind: "assistant_text",
      text: "x",
    },
  ]);
  assert.equal(stops(), 0);
});

test("after the watch is removed nothing stops anything", () => {
  const { target, blocks, stops, off } = setup();

  off();
  key(target, "Escape");
  blocks.upsert([user("u2", 2)]);
  assert.equal(stops(), 0);
  assert.equal(blocks.listenerCount(), 0);
});
