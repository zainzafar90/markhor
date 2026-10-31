import assert from "node:assert/strict";
import { test } from "node:test";

import { closeInline } from "./markdown-mend-inline.ts";
import { mendTail } from "./markdown-mend.ts";
import { parseMarkdown } from "../parse/markdown-parse.ts";

function mends(input: string, expected: string): void {
  assert.equal(closeInline(input), expected, JSON.stringify(input));
}

function stays(input: string): void {
  assert.equal(closeInline(input), null, JSON.stringify(input));
}

test("balanced text needs nothing", () => {
  ["plain words", "a **b** and *c* and `d` and ~~e~~", "[docs](https://x.dev) done", ""].forEach(
    stays,
  );
});

test("bold, italic and strike close, nested innermost first", () => {
  mends("**bold", "**bold**");
  mends("some *em", "some *em*");
  mends("a __b", "a __b__");
  mends("***both", "***both***");
  mends("~~gone", "~~gone~~");
  mends("**a *b", "**a *b***");
  mends("_a **b", "_a **b**_");
});

test("half-streamed closers complete", () => {
  mends("**bold*", "**bold**");
  mends("__b_", "__b__");
  mends("~~gone~", "~~gone~~");
});

test("bare openers, intraword marks, escapes and list markers stay literal", () => {
  ["**", "text **", "*", "~~", "`", "2*3 equals 6", "snake_case_name", "20~25 degrees"].forEach(
    stays,
  );
  [String.raw`\*not emphasis`, String.raw`a \** b`, "* item one", "- a\n* b", "~x~y"].forEach(
    stays,
  );
});

test("closers go before trailing whitespace", () => {
  mends("**bold ", "**bold** ");
  mends("*em\n", "*em*\n");
});

test("inline code closes and shields marks inside it", () => {
  mends("`code", "`code`");
  mends("call `a ** b", "call `a ** b`");
  mends("``a`", "``a```");
  stays("`done` after");
});

test("a link shows its text; the partial URL never shows", () => {
  mends("[docs](https://x.dev/lo", "[docs]()");
  mends("see [do", "see [do]()");
  mends("![alt](https://x/i.p", "![alt]()");
  mends("[**a", "[**a**]()");
  mends("**a [b", "**a [b]()**");
  mends("**see [a](http", "**see [a]()**");
  mends("[a](https://x.dev/(y", "[a]()");
  ["see [", "[x] task-like", "[a](https://x.dev/(y)) done", "[**a] done", "- [x", "- [ "].forEach(
    stays,
  );
});

test("a pending link renders as its text, not a link", () => {
  assert.deepEqual(parseMarkdown("see [docs](https://x.d", true).blocks, [
    {
      kind: "paragraph",
      children: [
        { kind: "text", text: "see " },
        { kind: "text", text: "docs" },
      ],
    },
  ]);
});

test("a setext underline in progress stays a paragraph", () => {
  assert.equal(mendTail("para\n-", "heading"), "para\n-​");
  assert.equal(mendTail("**b\n=", "heading"), "**b**\n=​");
  assert.equal(mendTail("para\n---", "heading"), null);
  assert.equal(parseMarkdown("para\n-", true).blocks[0]?.kind, "paragraph");
});

test("a partial delimiter row shows the table it becomes", () => {
  assert.equal(mendTail("| a | b |\n|-", "paragraph"), "| a | b |\n| --- | --- |");
  assert.equal(parseMarkdown("Intro\n| a | b |\n|", true).blocks[1]?.kind, "table");
  assert.equal(mendTail("a | b\n-", "paragraph"), null);
});

test("a half-typed opening fence is hidden until it opens", () => {
  assert.equal(mendTail("text\n``", "paragraph"), "text");
  assert.equal(mendTail("``", "paragraph"), "");
  assert.deepEqual(parseMarkdown("``", true).blocks, []);
});

test("a half-typed closing fence is dropped from the code", () => {
  assert.equal(mendTail("```ts\nfoo\n``", "code"), "```ts\nfoo");
  assert.equal(mendTail("````\nfoo\n```", "code"), "````\nfoo");
  assert.equal(mendTail("```ts\nfoo\n```", "code"), null);
  assert.equal(mendTail("    indented\n``", "code"), null);
  assert.equal(mendTail("| a |", "table"), null);
});
