import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { chat, env, NOW } from "../../conversations/sidebar-groups-fixture.ts";
import { summaryRows } from "../../conversations/sidebar-chat-rows.ts";
import {
  lastExchange,
  peekedRow,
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
    focused: false,
    draft: false,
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

test("focus or a non-empty draft retains a hover peek after pointer leave", () => {
  for (const retained of [
    { focused: true, draft: false },
    { focused: false, draft: true },
  ]) {
    const events: PeekEvent[] = [
      { type: "enter", id: "a" },
      { type: "timer" },
      { type: "retain", ...retained },
      { type: "leave" },
    ];
    const held = run(events);

    assert.equal(held.state.kind, "open");
    assert.equal(held.timer, null);
    assert.equal(run([...events, { type: "timer" }]).state.kind, "open");
    const entered = run([...events, { type: "enter", id: "b" }]).state;

    assert.equal(entered.kind === "open" && entered.id, "a");
    assert.equal(run([...events, { type: "close" }]).state.kind, "closed");
    assert.equal(
      run([...events, { type: "retain", focused: false, draft: false }]).timer,
      PEEK_CLOSE_MS,
    );
    assert.equal(
      run([...events, { type: "retain", focused: false, draft: false }, { type: "timer" }]).state
        .kind,
      "closed",
    );
  }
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

test("last exchange skips blank streaming blocks and rewound replies", () => {
  const blocks = [
    userBlock(1, "Hello"),
    agentBlock(2, "Actual reply"),
    agentBlock(3, "  \n"),
    { ...agentBlock(4, "Rewound"), rewound: "rewind" },
  ];

  assert.deepEqual(lastExchange(blocks), { user: "Hello", agent: "Actual reply" });
});

test("re-entering a retained peek cancels leave before focus and draft are released", () => {
  const events: PeekEvent[] = [
    { type: "enter", id: "a" },
    { type: "timer" },
    { type: "retain", focused: true, draft: true },
    { type: "leave" },
    { type: "enter", id: "a" },
    { type: "retain", focused: false, draft: false },
  ];

  assert.equal(run(events).timer, null);
  assert.equal(run([...events, { type: "timer" }]).state.kind, "open");
});

const [card, evicted] = summaryRows(
  env({
    chats: [
      chat("a", null, new Date(NOW).toISOString()),
      chat("b", null, new Date(NOW - 1_000).toISOString()),
    ],
  }),
  NOW,
);

function peeking(id: string, draft: boolean): PeekState {
  return { kind: "open", id, via: "hover", leaving: false, focused: false, draft };
}

test("a peek with a draft survives its card leaving the deck", () => {
  assert.equal(peekedRow([card!], [evicted!], peeking("b", true), null), evicted);
});

test("a peek without a draft closes when its card leaves the deck", () => {
  assert.equal(peekedRow([card!], [evicted!], peeking("b", false), null), undefined);
});

test("a deck card is peeked and the open chat is not", () => {
  assert.equal(peekedRow([card!], [], peeking("a", false), null), card);
  assert.equal(peekedRow([card!], [], peeking("a", false), "a"), undefined);
});
