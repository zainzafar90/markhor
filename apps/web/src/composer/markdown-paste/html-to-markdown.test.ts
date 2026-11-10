import assert from "node:assert/strict";
import { test } from "node:test";

import { htmlToMarkdown } from "./html-to-markdown.ts";
import { fromDom, type PasteNode } from "./paste-node.ts";

type Child = PasteNode | string;

function h(tag: string, attrs: Record<string, string>, ...kids: Child[]): PasteNode {
  const children = kids.map((kid): PasteNode =>
    typeof kid === "string" ? { kind: "text", text: kid } : kid,
  );

  return { kind: "element", tag, attrs, children };
}

const md = (...nodes: Child[]): string =>
  htmlToMarkdown(
    nodes.map((n): PasteNode => (typeof n === "string" ? { kind: "text", text: n } : n)),
  );

test("headings, paragraphs and rules", () => {
  assert.equal(
    md(h("h2", {}, "Title"), h("p", {}, "one"), h("hr", {}), h("p", {}, "two")),
    "## Title\n\none\n\n---\n\ntwo",
  );
});

test("bold, italic and strike keep edge spaces outside markers", () => {
  assert.equal(
    md(h("p", {}, h("strong", {}, "a "), h("em", {}, "b"), h("del", {}, "c"))),
    "**a** *b*~~c~~",
  );
});

test("links keep only http, https and mailto", () => {
  assert.equal(md(h("a", { href: "https://x.dev/a" }, "site")), "[site](https://x.dev/a)");
  assert.equal(md(h("a", { href: "mailto:a@b.co" }, "mail")), "[mail](mailto:a@b.co)");
  assert.equal(md(h("a", { href: "javascript:alert(1)" }, "bad")), "bad");
  assert.equal(md(h("a", { href: "https://x.dev" }, "https://x.dev")), "https://x.dev");
  assert.equal(md(h("a", { href: "https://x.dev/a)b" }, "t")), "t");
});

test("inline code widens its fence around backticks", () => {
  assert.equal(md(h("code", {}, "a`b")), "``a`b``");
  assert.equal(md(h("code", {}, "`a")), "`` `a ``");
});

test("code blocks keep language and widen over inner fences", () => {
  const pre = h("pre", {}, h("code", { class: "language-ts" }, "let a = 1;\n  b();\n"));

  assert.equal(md(pre), "```ts\nlet a = 1;\n  b();\n```");
  assert.equal(md(h("pre", {}, h("code", {}, "```\nx\n```"))), "````\n```\nx\n```\n````");
});

test("lists nest, number from start and carry tasks", () => {
  const nested = h("ul", {}, h("li", {}, "a", h("ul", {}, h("li", {}, "b"))), h("li", {}, "c"));

  assert.equal(md(nested), "- a\n  - b\n- c");
  assert.equal(md(h("ol", { start: "3" }, h("li", {}, "x"), h("li", {}, "y"))), "3. x\n4. y");
  assert.equal(
    md(
      h(
        "ul",
        {},
        h("li", {}, h("input", { type: "checkbox", checked: "" }), "done"),
        h("li", {}, h("input", { type: "checkbox" }), "todo"),
      ),
    ),
    "- [x] done\n- [ ] todo",
  );
});

test("blockquotes prefix every line", () => {
  assert.equal(md(h("blockquote", {}, h("p", {}, "a"), h("p", {}, "b"))), "> a\n>\n> b");
});

test("tables get a separator, alignment and escaped pipes", () => {
  const table = h(
    "table",
    {},
    h("thead", {}, h("tr", {}, h("th", {}, "A"), h("th", { align: "right" }, "B"))),
    h("tbody", {}, h("tr", {}, h("td", {}, "x|y"), h("td", {}, "2"))),
  );

  assert.equal(md(table), "| A | B |\n| --- | ---: |\n| x\\|y | 2 |");
});

test("scripts, styles, buttons and images vanish", () => {
  assert.equal(
    md(
      h(
        "p",
        {},
        "a",
        h("script", {}, "evil()"),
        h("style", {}, "p{}"),
        h("img", { src: "x" }),
        h("button", {}, "Copy"),
      ),
    ),
    "a",
  );
});

test("html whitespace collapses but nbsp indent stays", () => {
  assert.equal(md(h("p", {}, "a\n   b  c")), "a b  c");
});

test("fenced code is never reflowed by tidy", () => {
  assert.equal(md(h("pre", {}, h("code", {}, "a\n\n\n\nb"))), "```\na\n\n\n\nb\n```");
});

const el = (localName: string, kids: unknown[] = [], attrs: Record<string, string> = {}): never =>
  ({
    nodeType: 1,
    localName,
    textContent: null,
    childNodes: kids,
    hasAttribute: (n: string) => n in attrs,
    getAttribute: (n: string) => attrs[n] ?? null,
  }) as never;

test("the dom adapter keeps safe attrs only and caps depth", () => {
  const text = { nodeType: 3, textContent: "hi", childNodes: [] } as never;
  const root = {
    nodeType: 9,
    textContent: null,
    childNodes: [el("a", [text], { href: "https://x.dev", onclick: "x()" })],
  } as never;
  const [node] = fromDom(root);

  assert.deepEqual(node, {
    kind: "element",
    tag: "a",
    attrs: { href: "https://x.dev" },
    children: [{ kind: "text", text: "hi" }],
  });

  let deep: unknown = text;

  for (let i = 0; i < 200; i++) {
    deep = el("div", [deep]);
  }

  assert.doesNotThrow(() =>
    fromDom({ nodeType: 9, textContent: null, childNodes: [deep] } as never),
  );
});
