import assert from "node:assert/strict";
import { test } from "node:test";

import { closeInline } from "./markdown-mend-inline.ts";
import { parseMarkdown } from "../parse/markdown-parse.ts";

function shown(source: string): string {
  return JSON.stringify(parseMarkdown(source, true).blocks);
}

function finished(source: string): string {
  return JSON.stringify(parseMarkdown(source, false).blocks);
}

test("fenced code in a list is never mended and later content stays", () => {
  const json = shown("- item\n  ~~~\n  [doc](broken\n  ~~~\n  Warning: **keep");

  assert.ok(json.includes("[doc](broken"), json);
  assert.ok(json.includes('{"kind":"strong","children":[{"kind":"text","text":"keep"}]}'), json);
  assert.ok(shown("- a\n  ````\n  **x").includes('"**x"'));
  assert.ok(shown("> ~~~~\n> `a [b").includes('"`a [b"'));
});

test("a link destination with a space is not a pending link", () => {
  assert.equal(closeInline("see [doc](broken and more words"), null);
  assert.equal(closeInline("see [doc](broken\nmore words"), null);
  assert.equal(closeInline("a [doc](broken and **b"), "a [doc](broken and **b**");
});

test("a link title belongs to the finished link and is never mended", () => {
  for (const source of [
    '[docs](https://x "title [literal")',
    '[docs](https://x "title *literal")',
    "see [a](b 'c [d') and [e](f (g *h)) done",
  ]) {
    assert.equal(closeInline(source), null, source);
    assert.equal(shown(source), finished(source), source);
  }

  assert.equal(closeInline('see [docs](https://x "tit'), "see [docs]()");
  assert.equal(closeInline('x [a](b "t") *c'), 'x [a](b "t") *c*');
});

test("a mark just before a link stays open past it", () => {
  assert.equal(closeInline("**[a](b) c"), "**[a](b) c**");
  assert.equal(closeInline('**[a](b "t") *c'), '**[a](b "t") *c***');
});

test("finished Markdown parses as written; only streaming text is mended", () => {
  assert.ok(finished("Log [INFO]").includes('"Log [INFO]"'));
  assert.equal(parseMarkdown("Title\n=", false).blocks[0]?.kind, "heading");
  assert.ok(!finished("- **a [b").includes("strong"));
  assert.ok(!shown("Log [INFO]").includes("[INFO]"));
  assert.equal(parseMarkdown("Title\n=", true).blocks[0]?.kind, "paragraph");
});

test("a paragraph a blank line closed is not mended", () => {
  assert.equal(shown("- **a\n\n").includes("strong"), false);
  assert.equal(shown("**a\n\n").includes("strong"), false);
});
