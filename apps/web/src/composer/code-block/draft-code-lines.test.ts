import assert from "node:assert/strict";
import { test } from "node:test";

import type { CodeLine } from "../../markdown/parse/markdown-tree.ts";
import { createCoalescer, mergeStaleLines } from "./draft-code-lines.ts";

const text = (lines: readonly CodeLine[]) =>
  lines.map((line) => line.map((span) => span.text).join("")).join("\n");
const tone = (value: string): CodeLine => [{ text: value, tone: "hl-keyword" }];

test("unchanged lines keep tones and changed lines go plain", () => {
  const out = mergeStaleLines([tone("let a"), tone("b")], "let a\nbc");

  assert.equal(out[0]?.[0]?.tone, "hl-keyword");
  assert.equal(out[1]?.[0]?.tone, null);
  assert.equal(text(out), "let a\nbc");
});

test("added, removed and empty lines still match the text", () => {
  const previous = [tone("a"), tone("b")];

  for (const current of ["a", "a\nb\nc", "", "a\n\nb"]) {
    assert.equal(text(mergeStaleLines(previous, current)), current);
  }

  assert.equal(text(mergeStaleLines(null, "x\ny")), "x\ny");
});

test("only the latest waiting text is sent after the answer", async () => {
  const sent: string[] = [];
  const done: string[] = [];
  const gates: Array<() => void> = [];
  const c = createCoalescer<string, string>(
    (item) =>
      new Promise((resolve) => {
        sent.push(item);
        gates.push(() => resolve(item));
      }),
    (item) => done.push(item),
    () => assert.fail("no failure expected"),
  );

  c.request("a");
  c.request("b");
  c.request("c");
  assert.deepEqual(sent, ["a"]);
  gates[0]?.();
  await Promise.resolve();
  await Promise.resolve();
  assert.deepEqual(sent, ["a", "c"]);
  c.stop();
  gates[1]?.();
  await Promise.resolve();
  assert.deepEqual(done, ["a"]);
});
