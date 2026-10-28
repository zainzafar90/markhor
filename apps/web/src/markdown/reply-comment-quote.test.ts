import assert from "node:assert/strict";
import { test } from "node:test";

import { quoteFromRange, type QuoteNode } from "./reply-comment-quote.ts";

function text(textContent: string): QuoteNode {
  return { nodeType: 3, textContent, childNodes: [] };
}

function source(tagName: string, value: string, visible: string): QuoteNode {
  return {
    nodeType: 1,
    tagName,
    textContent: visible,
    childNodes: [text(visible)],
    getAttribute: (name) => (name === "data-reply-source" ? value : null),
    matches: () => false,
  };
}

function quote(children: QuoteNode[]): string {
  return quoteFromRange({
    cloneContents: () => ({ nodeType: 11, textContent: null, childNodes: children }),
  });
}

test("selecting across a drawn diagram quotes its source with block boundaries", () => {
  assert.equal(
    quote([text("Before"), source("FIGURE", "graph TD\nA-->B", "Diagram"), text("After")]),
    "Before\ngraph TD\nA-->B\nAfter",
  );
});

test("selecting across an inline formula quotes TeX without repeating rendered glyphs", () => {
  assert.equal(quote([text("Use "), source("SPAN", "x^2", "x2"), text(" here")]), "Use x^2 here");
});

test("a selection inside a formula resolves source from its original ancestor", () => {
  const formula = source("SPAN", "x^2", "x2");
  const glyphs = { ...text("x"), parentNode: formula };

  assert.equal(
    quoteFromRange({
      commonAncestorContainer: glyphs,
      cloneContents: () => text("x"),
    }),
    "x^2",
  );
});
