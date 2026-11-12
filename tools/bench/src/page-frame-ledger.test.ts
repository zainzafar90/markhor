import assert from "node:assert/strict";
import { test } from "node:test";

import { createFrameLedger } from "./page-frame-ledger.ts";
import { PROBE_SCRIPT } from "./page-probe.ts";

test("a task mutation before the frame is credited to that frame", () => {
  const ledger = createFrameLedger<string>();

  ledger.add("task");
  assert.deepEqual(ledger.settle(), ["task"]);
});

test("a mutation inside rAF, before or after the ticker, shares the frame", () => {
  const ledger = createFrameLedger<string>();

  ledger.add("before ticker");
  /* the ticker posts its message here */
  ledger.add("after ticker");
  assert.deepEqual(ledger.settle(), ["before ticker", "after ticker"]);
});

test("a mutation after the paint message waits for the next frame", () => {
  const ledger = createFrameLedger<string>();

  ledger.add("a");
  assert.deepEqual(ledger.settle(), ["a"]);
  ledger.add("b");
  assert.deepEqual(ledger.settle(), ["b"]);
  assert.deepEqual(ledger.settle(), []);
});

test("with no frame, mutations stay queued until one paints", () => {
  const ledger = createFrameLedger<number>();

  ledger.add(1);
  ledger.add(2);
  assert.deepEqual(ledger.settle(), [1, 2]);
});

test("the init script parses as plain JavaScript", () => {
  assert.doesNotThrow(() => new Function(PROBE_SCRIPT));
});
