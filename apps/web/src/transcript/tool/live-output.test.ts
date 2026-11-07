import assert from "node:assert/strict";
import { test } from "node:test";

import {
  FINISHED_TOOL_LIMIT,
  LIVE_MAX_CHARS,
  LIVE_MAX_LINES,
  capLiveText,
  createLiveOutputStore,
  foldProgress,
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

test("a progress line gives way to the next line", () => {
  const first = withLiveOutput(new Map(), frame("50%\r60%\r70%\ndone\n"));

  assert.equal(first.get("r|t"), "70%\ndone\n");
  assert.equal(shownLines(first.get("r|t") ?? ""), "70%\ndone");

  const bar = withLiveOutput(withLiveOutput(first, frame("80%\r")), frame("90%\r"));

  assert.equal(bar.get("r|t"), "70%\ndone\n90%\r");
  assert.equal(shownLines(bar.get("r|t") ?? ""), "70%\ndone\n90%");
  assert.equal(foldProgress("a\r", "\nb\n"), "a\nb\n");
  assert.equal(foldProgress("\r", "x\r"), "x\r");
});

test("only the last 200 lines are kept", () => {
  const text = Array.from({ length: 500 }, (_, index) => `l${index}`).join("\n");
  const kept = capLiveText(text);

  assert.equal(kept.split("\n").length, LIVE_MAX_LINES + 1);
  assert.ok(kept.endsWith("l499"));
});

test("only the last 64 KB is kept, cut at a line start", () => {
  const kept = capLiveText(`${"x".repeat(LIVE_MAX_CHARS * 2)}\nend\n`);

  assert.equal(kept, "end\n");
  assert.ok(capLiveText("ab\n".repeat(LIVE_MAX_CHARS)).length <= LIVE_MAX_CHARS);
});

test("a cut between a key and its value drops the whole line", () => {
  const text = `${"p".repeat(LIVE_MAX_CHARS - 12)}api_key=SECRETVALUE\nnext\n`;
  const kept = capLiveText(text);

  assert.ok(!kept.includes("SECRETVALUE"));
  assert.equal(kept, "next\n");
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

test("frames for a finished tool or run are ignored", () => {
  const store = createLiveOutputStore();

  store.apply(frame("a"));
  store.clearTool("r", "t");
  store.apply(frame("late"));
  store.apply(frame("late", true));

  assert.equal(store.tail("r", "t"), undefined);

  store.clearRun("r");
  store.apply({ ...frame("late"), tool_id: "other" });

  assert.equal(store.tail("r", "other"), undefined);
  assert.equal(store.tail("r2", "t"), undefined);
});

test("finished memory is bounded and reset clears everything", () => {
  const store = createLiveOutputStore();

  for (let n = 0; n < FINISHED_TOOL_LIMIT + 5; n += 1) {
    store.clearTool("r", `t${n}`);
  }

  store.apply({ ...frame("again"), tool_id: "t0" });

  assert.equal(store.tail("r", "t0"), "again");

  store.apply({ ...frame("keep"), tool_id: "k" });
  store.clearRun("gone");
  store.reset();

  assert.equal(store.tail("r", "k"), undefined);

  store.apply({ ...frame("fresh"), run_id: "gone" });

  assert.equal(store.tail("gone", "t"), "fresh");
});
