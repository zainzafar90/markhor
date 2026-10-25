import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "./markdown-parse.ts";
import { withTail } from "./markdown-tail.ts";
import { codeText } from "./markdown-tree.ts";

test("streamed text joins the last paragraph and keeps earlier blocks", () => {
  const { blocks } = parseMarkdown("# Title\n\nHello", true);
  const joined = withTail(blocks, " world");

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
  const { blocks } = parseMarkdown("```ts\nconst a = 1;", true);
  const code = withTail(blocks, "\nconst b")[0];

  assert.ok(code?.kind === "code");
  assert.equal(codeText(code.lines), "const a = 1;\nconst b");
});

test("streamed text goes into the last list item", () => {
  const { blocks } = parseMarkdown("- one\n- tw", true);
  const list = withTail(blocks, "o")[0];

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
  const { blocks } = parseMarkdown("## Done", true);
  const joined = withTail(blocks, " now\nnext");

  assert.deepEqual(joined[0], {
    kind: "heading",
    depth: 2,
    children: [
      { kind: "text", text: "Done" },
      { kind: "text", text: " now" },
    ],
  });
  assert.deepEqual(joined[1], { kind: "paragraph", children: [{ kind: "text", text: "next" }] });
  assert.deepEqual(withTail(blocks, ""), blocks);
});

test("text after a closing fence leaves the code block", () => {
  const parsed = "```ts\nconst a = 1;\n";
  const joined = withTail(parseMarkdown(parsed, true).blocks, "```\n\nThe end", parsed);

  assert.ok(joined[0]?.kind === "code");
  assert.equal(codeText(joined[0].lines), "const a = 1;");
  assert.deepEqual(joined[1], {
    kind: "paragraph",
    children: [{ kind: "text", text: "\nThe end" }],
  });
});

test("after a closed fence the tail is a paragraph", () => {
  const parsed = "```ts\nconst a = 1;\n```";
  const joined = withTail(parseMarkdown(parsed, true).blocks, "\n\nnext", parsed);

  assert.ok(joined[0]?.kind === "code");
  assert.equal(codeText(joined[0].lines), "const a = 1;");
  assert.equal(joined[1]?.kind, "paragraph");
});

test("a fence still typing its language adds no code line", () => {
  const code = withTail(parseMarkdown("```", true).blocks, "ts\nconst", "```")[0];

  assert.ok(code?.kind === "code");
  assert.equal(codeText(code.lines), "const");
});

test("a half-typed closing fence is not shown as code", () => {
  const { blocks } = parseMarkdown("```ts\nconst a = 1;", true);
  const code = withTail(blocks, "\n``")[0];

  assert.ok(code?.kind === "code");
  assert.equal(codeText(code.lines), "const a = 1;");
});

test("whitespace the parse trimmed still separates the next word", () => {
  const { blocks } = parseMarkdown("one two ", true);

  assert.deepEqual(withTail(blocks, "three", "one two ")[0], {
    kind: "paragraph",
    children: [
      { kind: "text", text: "one two" },
      { kind: "text", text: " three" },
    ],
  });
});

test("a table hides its tail and a blank line starts a paragraph", () => {
  const table = parseMarkdown("| a |\n|---|\n| b |", true).blocks;

  assert.deepEqual(withTail(table, "\n| c"), table);

  const split = withTail(parseMarkdown("one\n\n", true).blocks, "two", "one\n\n");

  assert.equal(split.length, 2);
});
