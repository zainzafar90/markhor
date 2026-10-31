import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "./markdown-parse.ts";
import { codeText, type MdBlock, type MdInline } from "./markdown-tree.ts";

function only(source: string): MdBlock {
  const { blocks } = parseMarkdown(source, false);

  assert.equal(blocks.length, 1, `expected one block for ${JSON.stringify(source)}`);

  return blocks[0] ?? { kind: "thematic_break" };
}

function inlinesOf(source: string): MdInline[] {
  const block = only(source);

  assert.equal(block.kind, "paragraph");

  return block.kind === "paragraph" ? block.children : [];
}

test("paragraph with text, emphasis, strong, delete and inline code", () => {
  assert.deepEqual(inlinesOf("a *b* **c** ~~d~~ `e`"), [
    { kind: "text", text: "a " },
    { kind: "emphasis", children: [{ kind: "text", text: "b" }] },
    { kind: "text", text: " " },
    { kind: "strong", children: [{ kind: "text", text: "c" }] },
    { kind: "text", text: " " },
    { kind: "delete", children: [{ kind: "text", text: "d" }] },
    { kind: "text", text: " " },
    { kind: "inline_code", text: "e" },
  ]);
});

test("hard line break", () => {
  assert.deepEqual(inlinesOf("one  \ntwo"), [
    { kind: "text", text: "one" },
    { kind: "break" },
    { kind: "text", text: "two" },
  ]);
});

test("headings keep their depth", () => {
  assert.deepEqual(only("### Title"), {
    kind: "heading",
    depth: 3,
    children: [{ kind: "text", text: "Title" }],
  });
});

test("ordered and unordered lists, nested, with task state", () => {
  const list = only("3. first\n4. second");

  assert.equal(list.kind === "list" && list.ordered && list.start, 3);

  const tasks = only("- [x] done\n- [ ] open\n- plain\n  - nested");

  assert.ok(tasks.kind === "list" && !tasks.ordered);
  assert.deepEqual(
    tasks.items.map((item) => item.task),
    ["checked", "unchecked", "none"],
  );
  assert.equal(tasks.items[2]?.children[1]?.kind, "list");
});

test("links, autolinks and images become typed nodes", () => {
  assert.deepEqual(inlinesOf("[docs](https://example.com/a) https://markhor.dev"), [
    { kind: "link", href: "https://example.com/a", children: [{ kind: "text", text: "docs" }] },
    { kind: "text", text: " " },
    {
      kind: "link",
      href: "https://markhor.dev/",
      children: [{ kind: "text", text: "https://markhor.dev" }],
    },
  ]);
  assert.deepEqual(inlinesOf("![a cat](https://example.com/cat.png)"), [
    { kind: "image", href: "https://example.com/cat.png", alt: "a cat" },
  ]);
});

test("fenced code keeps language and highlighted spans", () => {
  const code = only("```ts\nconst a = 1;\n// note\n```");

  assert.ok(code.kind === "code");
  assert.equal(code.language, "ts");
  assert.equal(codeText(code.lines), "const a = 1;\n// note");
  assert.deepEqual(code.lines[0]?.[0], { tone: "hljs-keyword", text: "const" });
  assert.deepEqual(code.lines[1], [{ tone: "hljs-comment", text: "// note" }]);
});

test("rust highlights; unknown languages stay plain", () => {
  const rust = only("```rust\nfn main() {}\n```");
  const other = only("```brainfuck\n+++\n```");

  assert.ok(rust.kind === "code" && rust.lines[0]?.some((span) => span.tone === "hljs-keyword"));
  assert.ok(other.kind === "code");
  assert.deepEqual(other.lines, [[{ tone: null, text: "+++" }]]);
});

test("multi-line tokens split per line", () => {
  const code = only("```ts\n/* a\nb */\n```");

  assert.ok(code.kind === "code");
  assert.deepEqual(code.lines, [
    [{ tone: "hljs-comment", text: "/* a" }],
    [{ tone: "hljs-comment", text: "b */" }],
  ]);
});

test("tables keep head, rows and alignment", () => {
  assert.deepEqual(only("| a | b | c |\n| :- | -: | :-: |\n| 1 | `2` | 3 |"), {
    kind: "table",
    align: ["left", "right", "center"],
    head: [
      [{ kind: "text", text: "a" }],
      [{ kind: "text", text: "b" }],
      [{ kind: "text", text: "c" }],
    ],
    rows: [
      [
        [{ kind: "text", text: "1" }],
        [{ kind: "inline_code", text: "2" }],
        [{ kind: "text", text: "3" }],
      ],
    ],
  });
});

test("blockquote and thematic break", () => {
  const { blocks } = parseMarkdown("> quoted\n\n---", false);

  assert.deepEqual(blocks, [
    {
      kind: "blockquote",
      children: [{ kind: "paragraph", children: [{ kind: "text", text: "quoted" }] }],
    },
    { kind: "thematic_break" },
  ]);
});

test("the tree is plain JSON", () => {
  const doc = parseMarkdown(
    "# a\n\n- [x] b\n\n```ts\nlet c = 1\n```\n\n| d |\n| - |\n| e |",
    false,
  );

  assert.deepEqual(JSON.parse(JSON.stringify(doc)), doc);
});

test("a formula marker inside a link or image address is the address again", () => {
  const address = "https://host.example/s?q=$$x$$";
  const link = inlinesOf(`[go](${address})`);
  const image = inlinesOf(`![a](${address})`);

  assert.deepEqual(link, [
    { kind: "link", href: address, children: [{ kind: "text", text: "go" }] },
  ]);
  assert.equal(image[0]?.kind === "image" ? image[0].href : "", address);
});
