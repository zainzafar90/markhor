import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { searchableText } from "./find-local.ts";
import { visibleText } from "./find-visible.ts";

test("a defined reference id is dropped but the label stays", () => {
  assert.equal(
    visibleText("see [docs][Ref] and [x][nope]\n\n[ref]: https://x.dev\n"),
    "see [docs] and [x][nope]\n\n",
  );
  assert.equal(visibleText("[a][ref] [b][]\n[REF]: u"), "[a] [b][]\n");
});

test("reference ids inside fences stay", () => {
  assert.equal(visibleText("```\n[a][ref]\n```\n[ref]: u\n"), "```\n[a][ref]\n```\n");
});

test("reference syntax in code spans and escapes stays text", () => {
  assert.equal(visibleText("`[x][ref]` and [y][ref]\n[ref]: u\n"), "`[x][ref]` and [y]\n");
  assert.equal(visibleText("``a ` [x][ref]`` [z][ref]\n[ref]: u"), "``a ` [x][ref]`` [z]\n");
  assert.equal(visibleText("\\[x\\][ref] [x]\\[ref]\n[ref]: u"), "\\[x\\][ref] [x]\\[ref]\n");
});

test("a code span can open on one line and close on the next", () => {
  assert.equal(
    visibleText("a `[x][ref]\nstill` [y][ref]\n[ref]: u\n"),
    "a `[x][ref]\nstill` [y]\n",
  );
  assert.equal(visibleText("a ` [x][ref]\n\n[y][ref]\n[ref]: u"), "a ` [x]\n\n[y]\n");
});

test("plain text comes back untouched", () => {
  assert.equal(visibleText("a **b** `c`"), "a **b** `c`");
});

test("link targets and titles are dropped but labels stay", () => {
  assert.equal(visibleText('see [docs](https://x.dev/a_(b) "Title") now'), "see [docs] now");
  assert.equal(visibleText("[a](<u r l>) and [b]( c )"), "[a] and [b]");
  assert.equal(visibleText("[a](broken and ](ok)"), "[a](broken and ]");
});

test("images vanish with their alt text", () => {
  assert.equal(visibleText("x ![chart [1]](a.png) y"), "x  y");
});

test("fence languages are dropped but code stays", () => {
  assert.equal(
    visibleText("```rust\nlet x = [1](2);\n```\nafter"),
    "```\nlet x = [1](2);\n```\nafter",
  );
  assert.equal(visibleText("~~~ python\nx\n~~~\n"), "~~~\nx\n~~~\n");
});

test("a closing fence ends the block", () => {
  assert.equal(visibleText("```a\n```\n[l](u)"), "```\n```\n[l]");
});

test("definitions vanish and footnotes stay", () => {
  assert.equal(visibleText("[id]: https://x.dev\ntext"), "text");
  assert.equal(visibleText("[^1]: note body"), "[^1]: note body");
});

test("only replies are counted as shown; prompts are plain text", () => {
  const base = { ordinal: 1, command_id: null, run_id: null };
  const text = "[the guide](https://x.dev/guide)";
  const reply: Block = { ...base, block_id: "txt:r:1", kind: "assistant_text", text };
  const prompt: Block = {
    ...base,
    block_id: "cmd:1",
    kind: "user_text",
    text,
    status: "delivered",
    recovery: null,
  };

  assert.equal(searchableText(reply), "[the guide]");
  assert.equal(searchableText(prompt), text);
});
