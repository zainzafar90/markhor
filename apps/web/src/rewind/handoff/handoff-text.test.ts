import assert from "node:assert/strict";
import test from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { buildHandoffText, HANDOFF_HEAD, LEFT_OUT } from "./handoff-text.ts";

const base = { block_id: "b", ordinal: 1, command_id: null, run_id: null };
const you = (text: string): Block =>
  ({ ...base, kind: "user_text", text, status: "completed", recovery: null }) as Block;
const agent = (text: string): Block => ({ ...base, kind: "assistant_text", text });

test("keeps messages in order with who said them", () => {
  const text = buildHandoffText([you("hi"), agent("hello")], false);

  assert.equal(text, `${HANDOFF_HEAD}\n\nYou: hi\n\nAgent: hello\n\n`);
});

test("skips tools, empty text and rewound messages", () => {
  const tool = { ...base, kind: "notice", text: "n" } as Block;
  const folded = { ...you("gone"), rewound: "r" } as Block;
  const text = buildHandoffText([tool, you("  "), folded, you("kept")], false);

  assert.equal(text, `${HANDOFF_HEAD}\n\nYou: kept\n\n`);
});

test("over the cap drops the oldest and says so", () => {
  const text = buildHandoffText([you("a".repeat(40)), you("new")], false, 20);

  assert.equal(text, `${HANDOFF_HEAD}\n\n${LEFT_OUT}\n\nYou: new\n\n`);
});

test("one oversize message keeps its tail", () => {
  const text = buildHandoffText([you("x".repeat(100))], false, 10);

  assert.ok(text.includes(`${LEFT_OUT}\n\n…${"x".repeat(9)}\n\n`));
});

test("unloaded older pages are flagged", () => {
  assert.ok(buildHandoffText([you("hi")], true).includes(LEFT_OUT));
  assert.ok(!buildHandoffText([you("hi")], false).includes(LEFT_OUT));
});
