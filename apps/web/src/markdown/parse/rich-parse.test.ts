import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "./markdown-parse.ts";
import type { MdBlock, MdInline } from "./markdown-tree.ts";
import { imageNode } from "../blocks/rich-image-target.ts";

function blocksOf(source: string, streaming = false, singleDollar = false): MdBlock[] {
  return parseMarkdown(source, streaming, { singleDollar }).blocks;
}

function inlinesOf(source: string, singleDollar = false): MdInline[] {
  const block = blocksOf(source, false, singleDollar)[0];

  assert.ok(block?.kind === "paragraph");

  return block.children;
}

test("a closed mermaid fence becomes a diagram, so it can draw", () => {
  assert.deepEqual(blocksOf("```mermaid\nA-->B\n```"), [{ kind: "diagram", source: "A-->B" }]);
});

test("an open mermaid fence stays code while streaming, so the source shows until it closes", () => {
  const [block] = blocksOf("```mermaid\nA-->B", true);

  assert.ok(block?.kind === "code");
  assert.equal(block.language, "mermaid");
});

test("a mermaid fence that closes while streaming is a diagram at once", () => {
  assert.equal(blocksOf("```mermaid\nA-->B\n```", true)[0]?.kind, "diagram");
});

test("only the exact language mermaid is a diagram, so agent quirks stay code", () => {
  for (const language of ["mmd", "flowchart", "Mermaid", "mermaid-js"]) {
    assert.equal(blocksOf(`\`\`\`${language}\nA-->B\n\`\`\``)[0]?.kind, "code", language);
  }
});

test("a mermaid fence inside a list item draws too", () => {
  const [list] = blocksOf("- item\n\n  ```mermaid\n  A-->B\n  ```");

  assert.ok(list?.kind === "list");
  assert.ok(list.items[0]?.children.some((child) => child.kind === "diagram"));
});

test("a dollar block alone becomes a math block", () => {
  assert.deepEqual(blocksOf("$$\nx^2 + y^2\n$$"), [{ kind: "math", tex: "x^2 + y^2" }]);
});

test("a math fence becomes a math block once closed and code while open", () => {
  assert.deepEqual(blocksOf("```math\nx^2\n```"), [{ kind: "math", tex: "x^2" }]);
  assert.equal(blocksOf("```math\nx^2", true)[0]?.kind, "code");
});

test("paren math inside a sentence becomes an inline formula", () => {
  assert.deepEqual(inlinesOf("area is \\(\\pi r^2\\) here"), [
    { kind: "text", text: "area is " },
    { kind: "math", tex: "\\pi r^2", display: false },
    { kind: "text", text: " here" },
  ]);
});

test("'$5 to $10' stays text by default and single-dollar math needs the setting", () => {
  assert.deepEqual(inlinesOf("pay $5 to $10 or $x$"), [
    { kind: "text", text: "pay $5 to $10 or $x$" },
  ]);
  assert.ok(inlinesOf("so $x$ ok", true).some((node) => node.kind === "math"));
});

test("math in code stays literal, so no marker leaks into a code sample", () => {
  const [code, paragraph] = blocksOf("```\n$$a$$\n```\n\n`\\(b\\)`");

  assert.ok(code?.kind === "code");
  assert.equal(code.lines[0]?.[0]?.text, "$$a$$");
  assert.ok(paragraph?.kind === "paragraph");
  assert.deepEqual(paragraph.children, [{ kind: "inline_code", text: "\\(b\\)" }]);
});

test("a github callout becomes a typed callout without its marker line", () => {
  const [callout] = blocksOf("> [!WARNING]\n> Do not do this.");

  assert.ok(callout?.kind === "callout");
  assert.equal(callout.variant, "warning");
  assert.deepEqual(callout.children, [
    { kind: "paragraph", children: [{ kind: "text", text: "Do not do this." }] },
  ]);
});

test("callout markers are case-insensitive, and unknown ones stay quotes", () => {
  assert.equal(blocksOf("> [!tip]\n> a")[0]?.kind, "callout");
  assert.equal(blocksOf("> [!FOO]\n> a")[0]?.kind, "blockquote");
  assert.equal(blocksOf("> [!NOTE] same line\n> a")[0]?.kind, "blockquote");
});

test("a details block holds a summary and parsed Markdown, closed by default", () => {
  const [details] = blocksOf("<details>\n<summary>More</summary>\n\nBody **bold**\n\n</details>");

  assert.ok(details?.kind === "details");
  assert.deepEqual(details.summary, [{ kind: "text", text: "More" }]);
  assert.equal(details.children[0]?.kind, "paragraph");
});

test("a details block written on one line keeps its body as Markdown", () => {
  const [details] = blocksOf("<details><summary>S</summary>inner *md*</details>");

  assert.ok(details?.kind === "details");
  assert.deepEqual(details.children[0], {
    kind: "paragraph",
    children: [
      { kind: "text", text: "inner " },
      { kind: "emphasis", children: [{ kind: "text", text: "md" }] },
    ],
  });
});

test("an unclosed details block and other tags stay text, so only the allow-list renders", () => {
  assert.equal(blocksOf("<details>\n<summary>x</summary>\n\nbody")[0]?.kind, "paragraph");
  assert.equal(blocksOf('<details onclick="x()">\n\nb\n\n</details>')[0]?.kind, "paragraph");
  assert.equal(blocksOf("<div>x</div>")[0]?.kind, "paragraph");
});

test("kbd, sub, sup and br render as parsed nodes", () => {
  assert.deepEqual(inlinesOf("press <kbd>Ctrl</kbd> H<sub>2</sub>O x<sup>2</sup><br>end"), [
    { kind: "text", text: "press " },
    { kind: "html_tag", tag: "kbd", children: [{ kind: "text", text: "Ctrl" }] },
    { kind: "text", text: " H" },
    { kind: "html_tag", tag: "sub", children: [{ kind: "text", text: "2" }] },
    { kind: "text", text: "O x" },
    { kind: "html_tag", tag: "sup", children: [{ kind: "text", text: "2" }] },
    { kind: "break" },
    { kind: "text", text: "end" },
  ]);
});

test("allowed tags with attributes or no closer stay text", () => {
  const nodes = inlinesOf('<kbd onclick="x">a</kbd> <sup>b');

  assert.ok(nodes.every((node) => node.kind === "text"));
});

test("footnotes number by first reference and collect at the end", () => {
  const blocks = blocksOf("A[^b] and B[^a]\n\n[^a]: Note A.\n\n[^b]: Note B.");
  const notes = blocks.at(-1);

  assert.ok(notes?.kind === "footnotes");
  assert.deepEqual(
    notes.items.map((item) => [item.number, item.id]),
    [
      [1, "b"],
      [2, "a"],
    ],
  );
  assert.equal(blocks.length, 2);
});

test("a footnote reference becomes a numbered reference node", () => {
  const nodes = inlinesOf("claim[^x]\n\n[^x]: src");

  assert.deepEqual(nodes.at(-1), { kind: "footnote_ref", number: 1, id: "x" });
});

test("repo image paths become local images and the unsafe stay inert", () => {
  assert.deepEqual(inlinesOf("![shot](docs/shot.png)"), [
    { kind: "local_image", path: "docs/shot.png", alt: "shot" },
  ]);
  assert.deepEqual(inlinesOf("![x](javascript:alert(1))"), [
    { kind: "image", href: null, alt: "x" },
  ]);
});

test("small raster data images show and svg or oversized data images do not", () => {
  const png = "data:image/png;base64,iVBORw0KGgo=";

  assert.deepEqual(inlinesOf(`![p](${png})`), [{ kind: "data_image", href: png, alt: "p" }]);
  assert.deepEqual(inlinesOf("![s](data:image/svg+xml;base64,PHN2Zz4=)"), [
    { kind: "image", href: null, alt: "s" },
  ]);
  assert.deepEqual(imageNode(`data:image/png;base64,${"A".repeat(1_500_000)}`, "h"), {
    kind: "image",
    href: null,
    alt: "h",
  });
});

test("a data image longer than the reply limit is inert", () => {
  const long = `data:image/png;base64,${"A".repeat(250_000)}`;

  assert.deepEqual(imageNode(long, "h"), { kind: "image", href: null, alt: "h" });
});

test("a fence title comes from the info string", () => {
  const [plain, quoted] = blocksOf(
    '```ts title=src/a.ts\nlet a;\n```\n\n```rs file="b c.rs"\nfn x() {}\n```',
  );

  assert.ok(plain?.kind === "code" && quoted?.kind === "code");
  assert.equal(plain.title, "src/a.ts");
  assert.equal(quoted.title, "b c.rs");
  assert.equal(quoted.language, "rs");
});
