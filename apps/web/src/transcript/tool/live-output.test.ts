import assert from "node:assert/strict";
import { test } from "node:test";

import {
  LIVE_MAX_CHARS,
  LIVE_MAX_LINES,
  capLiveText,
  createLiveOutputStore,
  shownLines,
  withLiveOutput,
} from "./live-output.ts";

const frame = (text: string, replace = false) => ({ run_id: "r", tool_id: "t", text, replace });

test("deltas append and a tail frame replaces", () => {
  const first = withLiveOutput(new Map(), frame("a\n"));
  const more = withLiveOutput(first, frame("b\n"));

  assert.equal(more.get("r|t"), "a\nb\n");
  assert.equal(withLiveOutput(more, frame("only\n", true)).get("r|t"), "only\n");
});

test("only the last 200 lines are kept", () => {
  const text = Array.from({ length: 500 }, (_, index) => `l${index}`).join("\n");
  const kept = capLiveText(text);

  assert.equal(kept.split("\n").length, LIVE_MAX_LINES + 1);
  assert.ok(kept.endsWith("l499"));
});

test("only the last 64 KB is kept", () => {
  const kept = capLiveText("x".repeat(LIVE_MAX_CHARS * 2));

  assert.equal(kept.length, LIVE_MAX_CHARS);
});

test("the row shows the last six lines", () => {
  assert.equal(shownLines("1\n2\n3\n4\n5\n6\n7\n8\n"), "3\n4\n5\n6\n7\n8");
  assert.equal(shownLines("one"), "one");
});

test("the result clears a tool and a run end clears the rest", () => {
  const store = createLiveOutputStore();
  let calls = 0;

  store.subscribe(() => (calls += 1));
  store.apply(frame("a"));
  store.apply({ ...frame("b"), tool_id: "u" });
  store.clearTool("r", "t");

  assert.equal(store.tail("r", "t"), undefined);
  assert.equal(store.tail("r", "u"), "b");

  store.clearRun("r");
  store.clearRun("r");

  assert.equal(store.tail("r", "u"), undefined);
  assert.equal(calls, 4);
});
