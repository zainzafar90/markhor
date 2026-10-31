import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "../parse/markdown-parse.ts";
import { withTail } from "./markdown-tail.ts";
import { codeText } from "../parse/markdown-tree.ts";

test("streamed text joins the last paragraph and keeps earlier blocks", () => {
  const doc = parseMarkdown("# Title\n\nHello", true);
  const { blocks } = doc;
  const joined = withTail(doc, " world");

  assert.equal(joined[0], blocks[0], "unchanged blocks keep identity");
  assert.deepEqual(joined[1], {
    kind: "paragraph",
    children: [
      { kind: "text", text: "Hello" },
      { kind: "text", text: " world" },
    ],
  });
});

test("streamed text inside an open fence stays in the code block", () => {
  const doc = parseMarkdown("```ts\nconst a = 1;", true);
  const code = withTail(doc, "\nconst b")[0];

  assert.ok(code?.kind === "code");
  assert.equal(codeText(code.lines), "const a = 1;\nconst b");
});

test("streamed text goes into the last list item", () => {
  const doc = parseMarkdown("- one\n- tw", true);
  const list = withTail(doc, "o")[0];

  assert.ok(list?.kind === "list");
  assert.deepEqual(list.items[1]?.children[0], {
    kind: "paragraph",
    children: [
      { kind: "text", text: "tw" },
      { kind: "text", text: "o" },
    ],
  });
});

test("a heading takes the rest of its line; later lines are a paragraph", () => {
  const doc = parseMarkdown("## Done", true);
  const { blocks } = doc;
  const joined = withTail(doc, " now\nnext");

  assert.deepEqual(joined[0], {
    kind: "heading",
    depth: 2,
    children: [
      { kind: "text", text: "Done" },
      { kind: "text", text: " now" },
    ],
  });
  assert.deepEqual(joined[1], { kind: "paragraph", children: [{ kind: "text", text: "next" }] });
  assert.deepEqual(withTail(doc, ""), blocks);
});

test("text after a closing fence leaves the code block", () => {
  const parsed = "```ts\nconst a = 1;\n";
  const joined = withTail(parseMarkdown(parsed, true), "```\n\nThe end", parsed);

  assert.ok(joined[0]?.kind === "code");
  assert.equal(codeText(joined[0].lines), "const a = 1;");
  assert.deepEqual(joined[1], {
    kind: "paragraph",
    children: [{ kind: "text", text: "\nThe end" }],
  });
});

test("after a closed fence the tail is a paragraph", () => {
  const parsed = "```ts\nconst a = 1;\n```";
  const joined = withTail(parseMarkdown(parsed, true), "\n\nnext", parsed);

  assert.ok(joined[0]?.kind === "code");
  assert.equal(codeText(joined[0].lines), "const a = 1;");
  assert.equal(joined[1]?.kind, "paragraph");
});

test("a fence still typing its language adds no code line", () => {
  const code = withTail(parseMarkdown("```", true), "ts\nconst", "```")[0];

  assert.ok(code?.kind === "code");
  assert.equal(codeText(code.lines), "const");
});

test("a half-typed closing fence is not shown as code", () => {
  const doc = parseMarkdown("```ts\nconst a = 1;", true);
  const code = withTail(doc, "\n``")[0];

  assert.ok(code?.kind === "code");
  assert.equal(codeText(code.lines), "const a = 1;");
});

test("whitespace the parse trimmed still separates the next word", () => {
  const doc = parseMarkdown("one two ", true);

  assert.deepEqual(withTail(doc, "three", "one two ")[0], {
    kind: "paragraph",
    children: [
      { kind: "text", text: "one two" },
      { kind: "text", text: " three" },
    ],
  });
});

test("a table hides its tail and a blank line starts a paragraph", () => {
  const table = parseMarkdown("| a |\n|---|\n| b |", true);

  assert.deepEqual(withTail(table, "\n| c"), table.blocks);

  const split = withTail(parseMarkdown("one\n\n", true), "two", "one\n\n");

  assert.equal(split.length, 2);
});
