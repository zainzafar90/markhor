import assert from "node:assert/strict";
import { test } from "node:test";

import { HIGHLIGHT_LIMIT_CHARS } from "../code/markdown-highlight.ts";
import { safeLinkHref, safeWebHref } from "./markdown-href.ts";
import { MAX_DEPTH, MAX_SOURCE_CHARS, parseMarkdown } from "./markdown-parse.ts";
import { answerParseRequest } from "./markdown-protocol.ts";

function json(source: string): string {
  return JSON.stringify(parseMarkdown(source, false));
}

test("raw HTML blocks and inline HTML stay text", () => {
  const { blocks } = parseMarkdown(
    '<script>alert(1)</script>\n\nhi <img src=x onerror="alert(1)">',
    false,
  );

  assert.deepEqual(blocks, [
    { kind: "paragraph", children: [{ kind: "text", text: "<script>alert(1)</script>" }] },
    {
      kind: "paragraph",
      children: [
        { kind: "text", text: "hi " },
        { kind: "text", text: '<img src=x onerror="alert(1)">' },
      ],
    },
  ]);
});

test("only http, https and mailto links survive", () => {
  for (const href of [
    "javascript:alert(1)",
    "JAVASCRIPT:alert(1)",
    " javascript:alert(1)",
    "java\tscript:alert(1)",
    "data:text/html,<script>alert(1)</script>",
    "vbscript:msgbox",
    "file:///etc/passwd",
    "/relative/path",
  ]) {
    assert.equal(safeLinkHref(href), null, href);
  }

  assert.equal(safeLinkHref("mailto:a@b.co"), "mailto:a@b.co");
  assert.equal(safeLinkHref("https://x.dev/p?q=1"), "https://x.dev/p?q=1");
});

test("an unsafe link renders its text without a link", () => {
  const { blocks } = parseMarkdown("[click](javascript:alert(1)) and <javascript:alert(2)>", false);

  assert.ok(!JSON.stringify(blocks).includes('"link"'));
  assert.deepEqual(blocks[0]?.kind === "paragraph" && blocks[0].children[0], {
    kind: "text",
    text: "click",
  });
});

test("images never carry a fetchable source, only a link target", () => {
  const { blocks } = parseMarkdown(
    "![tracker](https://evil.example/pixel.gif) ![x](javascript:alert(1)) ![ref][r]\n\n[r]: https://e.co/a.png",
    false,
  );
  const paragraph = blocks[0];

  assert.ok(paragraph?.kind === "paragraph");
  assert.deepEqual(
    paragraph.children.filter((node) => node.kind === "image"),
    [
      { kind: "image", href: "https://evil.example/pixel.gif", alt: "tracker" },
      { kind: "image", href: null, alt: "x" },
      { kind: "image", href: null, alt: "ref" },
    ],
  );
  assert.equal(safeWebHref("mailto:a@b.co"), null);
});

test("a url that is not http or https never becomes a web link", () => {
  assert.equal(safeWebHref("javascript:alert(1)"), null);
  assert.equal(safeWebHref("data:text/html,x"), null);
  assert.equal(safeWebHref("ftp://x.example/a"), null);
  assert.equal(safeWebHref("not a url"), null);
  assert.equal(safeWebHref(null), null);
  assert.equal(safeWebHref("https://github.com/z/r/pull/1"), "https://github.com/z/r/pull/1");
});

test("huge input is cut at the limit and reports what was omitted", () => {
  const source = "word ".repeat(MAX_SOURCE_CHARS / 5 + 1_000);
  const doc = parseMarkdown(source, false);

  assert.equal(doc.omitted, source.length - MAX_SOURCE_CHARS);
  assert.ok(json("small").includes('"omitted":0'));
});

test("huge code blocks skip highlighting", () => {
  const code = "let a = 1;\n".repeat(HIGHLIGHT_LIMIT_CHARS / 10);
  const block = parseMarkdown("```ts\n" + code + "```", false).blocks[0];

  assert.ok(block?.kind === "code");
  assert.ok(block.lines.every((line) => line.every((span) => span.tone === null)));
});

test("nesting deeper than the limit flattens to text", () => {
  const block = parseMarkdown(">".repeat(MAX_DEPTH + 10) + " deep", false).blocks[0];
  let depth = 0;
  let current = block;

  while (current?.kind === "blockquote") {
    depth += 1;
    current = current.children[0];
  }

  assert.ok(depth <= MAX_DEPTH + 1);
  assert.deepEqual(current, { kind: "paragraph", children: [{ kind: "text", text: "deep" }] });
});

test("a parser crash becomes a failed answer, not a thrown error", () => {
  const answer = answerParseRequest({ id: 7, text: ">".repeat(100_000) + " x", streaming: true });

  assert.equal(answer.id, 7);
  assert.equal(answer.kind, "failed");
});
