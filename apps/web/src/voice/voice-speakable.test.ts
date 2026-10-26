import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "../markdown/markdown-parse.ts";
import { speakableBlock, speakableReply } from "./voice-speakable.ts";

function spoken(source: string): string[] {
  return speakableBlock(parseMarkdown(source, false), "b1").segments.map((s) => s.text);
}

test("a code block is announced with its line count and never read", () => {
  assert.deepEqual(spoken("Here:\n\n```ts\nconst a = 1;\nconst b = 2;\n```\n"), [
    "Here:",
    "code, 2 lines, skipped",
  ]);
});

test("a one line code block says line, not lines", () => {
  assert.deepEqual(spoken("```\nls\n```"), ["code, 1 line, skipped"]);
});

test("a table is announced with its body row count and no cell is read", () => {
  assert.deepEqual(spoken("| a | b |\n|---|---|\n| secret1 | 2 |\n| 3 | 4 |"), ["a table, 2 rows"]);
});

test("a diagram and a math block are announced, not read", () => {
  assert.deepEqual(spoken("```mermaid\ngraph TD\nA-->B\n```"), ["a diagram, skipped"]);
  assert.deepEqual(spoken("```math\nx^2\n```"), ["a formula, skipped"]);
});

test("a link reads its text and never its address", () => {
  assert.deepEqual(spoken("See [the guide](https://example.com/a?x=1) now"), ["See the guide now"]);
});

test("a bare address in prose is read as a link", () => {
  assert.deepEqual(spoken("Open https://example.com/a/b?q=1 please"), ["Open a link please"]);
});

test("a file path reads only the file name, in prose and in code", () => {
  assert.deepEqual(spoken("Edit `apps/web/src/main.tsx` and src/app/index.ts."), [
    "Edit main.tsx and index.ts.",
  ]);
});

test("a fraction or a pair of words with a slash stays as written", () => {
  assert.deepEqual(spoken("Use and/or 10/26 here"), ["Use and/or 10/26 here"]);
});

test("other inline code is read as its text", () => {
  assert.deepEqual(spoken("Call `parseMarkdown` first"), ["Call parseMarkdown first"]);
});

test("emphasis and strong are read without their marks", () => {
  assert.deepEqual(spoken("a **bold** and *soft* ~~gone~~ word"), ["a bold and soft gone word"]);
});

test("a credential in prose is masked, not spoken", () => {
  const [text] = spoken("The key is sk-ant-abcdefghijklmnopqrstuvwx ok");

  assert.ok(text !== undefined && !text.includes("sk-ant"), text);
  assert.ok(text.includes("hidden"));
});

test("an ordered list reads its numbers and each item is its own piece", () => {
  assert.deepEqual(spoken("1. first\n2. second"), ["1. first", "2. second"]);
});

test("a bullet list reads each item and nested items too", () => {
  assert.deepEqual(spoken("- one\n  - inner\n- two"), ["one", "inner", "two"]);
});

test("a collapsed details block reads only its summary", () => {
  assert.deepEqual(spoken("<details>\n<summary>More</summary>\n\nhidden body\n\n</details>"), [
    "More",
  ]);
});

test("a heading is read as a piece of its own", () => {
  assert.deepEqual(spoken("## Result\n\nIt works."), ["Result", "It works."]);
});

test("each piece names the top level block it came from, for the highlight", () => {
  const block = speakableBlock(parseMarkdown("one\n\n- a\n- b\n\ntwo", false), "b9");

  assert.deepEqual(
    block.segments.map((s) => [s.blockId, s.blockIndex]),
    [
      ["b9", 0],
      ["b9", 1],
      ["b9", 1],
      ["b9", 2],
    ],
  );
});

test("text cut by the size limit says the rest is on screen", () => {
  const doc = { ...parseMarkdown("first", false), omitted: 10 };
  const texts = speakableBlock(doc, "b1").segments.map((s) => s.text);

  assert.deepEqual(texts, ["first", "The rest of this reply is on screen."]);
});

test("a reply that is mostly code says so once and reads no prose", () => {
  const code = "```ts\n" + "const value = compute(argument);\n".repeat(20) + "```";
  const block = speakableBlock(parseMarkdown(`Done.\n\n${code}`, false), "b1");
  const pieces = speakableReply([block]);

  assert.deepEqual(
    pieces.map((p) => p.text),
    ["This reply is mostly code; it's on screen."],
  );
});

test("a reply with real prose around a small snippet is read normally", () => {
  const prose = "This explains the change in plain words that matter to the reader. ".repeat(4);
  const block = speakableBlock(parseMarkdown(`${prose}\n\n\`\`\`\nx\n\`\`\``, false), "b1");
  const texts = speakableReply([block]).map((p) => p.text);

  assert.equal(texts.length, 2);
  assert.equal(texts[1], "code, 1 line, skipped");
});

test("a reply with no speakable text at all is an empty list, not a silent default", () => {
  assert.deepEqual(speakableReply([speakableBlock(parseMarkdown("---", false), "b1")]), []);
});

test("50 KB of markdown becomes speakable text well inside the 5 ms budget", () => {
  const unit =
    "Some **prose** with [a link](https://example.com) and `src/a/b.ts`.\n\n```ts\nlet a = 1;\n```\n\n| a |\n|---|\n| 1 |\n\n- x\n- y\n\n";
  let source = "";

  while (source.length < 50_000) {
    source += unit;
  }

  const doc = parseMarkdown(source, false);
  const runs: number[] = [];

  for (let run = 0; run < 15; run += 1) {
    const started = performance.now();

    speakableReply([speakableBlock(doc, "b1")]);
    runs.push(performance.now() - started);
  }

  const median = runs.toSorted((a, b) => a - b)[7] ?? Number.POSITIVE_INFINITY;

  assert.ok(median < 5, `median ${median.toFixed(2)} ms`);
});
