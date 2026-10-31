import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "../parse/markdown-parse.ts";
import { withTail } from "./markdown-tail.ts";
import { codeText, type MdBlock } from "../parse/markdown-tree.ts";

function streamed(parsed: string, tail: string): MdBlock[] {
  return withTail(parseMarkdown(parsed, true), tail, parsed);
}

function codeOf(blocks: readonly MdBlock[]): string {
  const code = blocks[0];

  assert.ok(code?.kind === "code", JSON.stringify(blocks));

  return codeText(code.lines);
}

test("a closing fence needs the opening character and at least its length", () => {
  const short = streamed("````\nfoo\n", "```\nbar");

  assert.equal(codeOf(short), "foo\n```\nbar");
  assert.equal(short.length, 1, "three backticks never close four");

  const tilde = streamed("```\nfoo\n", "~~~\nbar");

  assert.equal(codeOf(tilde), "foo\n~~~\nbar");
  assert.equal(tilde.length, 1, "tildes never close backticks");

  const longer = streamed("~~~\nfoo\n", "~~~~~\nafter");

  assert.equal(codeOf(longer), "foo");
  assert.equal(longer[1]?.kind, "paragraph");
});

test("a half-typed closer the mend hid resumes only to a valid fence", () => {
  assert.equal(codeOf(streamed("````\nfoo\n``", "`")), "foo", "still typing the closer");
  assert.equal(streamed("````\nfoo\n``", "``\nafter")[1]?.kind, "paragraph");
  assert.equal(codeOf(streamed("```\nfoo\n``", "x")), "foo\n``x", "it was code after all");
});

test("a closed fence is judged by its own character and length", () => {
  const open = streamed("````\nfoo\n```", "\nmore");

  assert.equal(codeOf(open), "foo\n```\nmore");
  assert.equal(open.length, 1);
});

test("a quote marker is code text in a top-level fence, never a closer", () => {
  const source = "~~~\nkeep\n> ~~";

  assert.deepEqual(parseMarkdown(source, true).blocks, parseMarkdown(source, false).blocks);

  const tail = streamed("```\nfoo\n", "> ```\nbar");

  assert.equal(codeOf(tail), "foo\n> ```\nbar");
  assert.equal(tail.length, 1);
});

test("a closer needs its container prefix and at most three spaces", () => {
  const quote = streamed("> ```\n> foo\n", "> ```\nafter")[0];

  assert.ok(quote?.kind === "blockquote");
  assert.equal(codeOf(quote.children), "foo");

  const deep = "- ```\n  foo\n      ``";

  assert.deepEqual(parseMarkdown(deep, true).blocks, parseMarkdown(deep, false).blocks);
  assert.equal(codeOf(streamed("```\nfoo\n", "    ```\nbar")), "foo\n    ```\nbar");
});

test("an empty closed fence ends the code before the tail", () => {
  const blocks = streamed("```\n```", "\nafter");

  assert.equal(codeOf(blocks), "");
  assert.equal(blocks[1]?.kind, "paragraph");
});

test("an indent-only line in list code adds no row yet", () => {
  const list = streamed("- a\n  ~~~\n  code", "\n  ")[0];

  assert.ok(list?.kind === "list");
  assert.equal(codeOf(list.items[0]?.children.slice(1) ?? []), "code");
});
