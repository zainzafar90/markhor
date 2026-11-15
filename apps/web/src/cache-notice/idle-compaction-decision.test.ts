import assert from "node:assert/strict";
import { test } from "node:test";

import { IDLE_COMPACT_MIN_TOKENS } from "../contract/cache/idle-compaction-contract.ts";
import {
  compactsBeforeSending,
  idleCompactionText,
  skipIdleCompactionOnce,
  takeSkipIdleCompaction,
} from "./idle-compaction-decision.ts";

const HOUR = 3_600_000;
const big = { idleMs: 2 * HOUR, tokens: 250_000 };

test("mode on, Claude and a big context compact first", () => {
  assert.equal(compactsBeforeSending("on_return", "claude", big), true);
});

test("mode never or not yet loaded keeps the old notice", () => {
  assert.equal(compactsBeforeSending("never", "claude", big), false);
  assert.equal(compactsBeforeSending(undefined, "claude", big), false);
});

test("other agents are not compacted first", () => {
  assert.equal(compactsBeforeSending("on_return", "codex", big), false);
});

test("the size floor is the server's, inclusive", () => {
  const under = { ...big, tokens: IDLE_COMPACT_MIN_TOKENS - 1 };
  const exact = { ...big, tokens: IDLE_COMPACT_MIN_TOKENS };

  assert.equal(compactsBeforeSending("on_return", "claude", under), false);
  assert.equal(compactsBeforeSending("on_return", "claude", exact), true);
});

test("the line says how long and how much", () => {
  assert.equal(
    idleCompactionText({ idleMs: 2 * HOUR, tokens: 120_000 }),
    "Idle 2 h · will compact about 120K tokens before sending",
  );
});

test("a skip applies to one send only", () => {
  skipIdleCompactionOnce("chat");

  assert.equal(takeSkipIdleCompaction("chat"), true);
  assert.equal(takeSkipIdleCompaction("chat"), false);
  assert.equal(takeSkipIdleCompaction("other"), false);
});
