import assert from "node:assert/strict";
import { test } from "node:test";

import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import { HighlightedText } from "./highlighted-text.ts";
import { splitHighlights } from "./search-highlight.ts";

function marked(text: string, query: string): string[] {
  return splitHighlights(text, query)
    .filter((part) => part.match)
    .map((part) => part.text);
}

test("every query word is marked, case-insensitively, text kept intact", () => {
  const text = "The Flaky test was a race in the queue; flaky again.";
  const parts = splitHighlights(text, "  flaky QUEUE ");

  assert.equal(parts.map((part) => part.text).join(""), text);
  assert.deepEqual(marked(text, "  flaky QUEUE "), ["Flaky", "queue", "flaky"]);
});

test("the longest overlapping word wins", () => {
  assert.deepEqual(marked("testing", "te testing"), ["testing"]);
});

test("regex-special characters in the query are matched literally", () => {
  const text = "run a.*b then (x|y) costs $5 [ok]? \\d+";

  assert.deepEqual(marked(text, "a.* (x|y) $5 [ok]? \\d+"), [
    "a.*",
    "(x|y)",
    "$5",
    "[ok]?",
    "\\d+",
  ]);
  assert.deepEqual(marked("aaa", ".*"), []);
});

test("empty query or text gives one plain part or none", () => {
  assert.deepEqual(splitHighlights("plain", "   "), [{ text: "plain", match: false }]);
  assert.deepEqual(splitHighlights("", "x"), []);
});

test("rendered snippets escape markup instead of injecting it", () => {
  const text = '<img src=x onerror="alert(1)"> queue <script>bad()</script>';
  const html = renderToStaticMarkup(createElement(HighlightedText, { text, query: "queue img" }));

  assert.ok(!html.includes("<img"));
  assert.ok(!html.includes("<script"));
  assert.ok(html.includes('<span>&lt;</span><mark class="search-mark">img</mark>'));
  assert.ok(html.includes('<mark class="search-mark">queue</mark>'));
  assert.ok(html.includes("&lt;script&gt;bad()&lt;/script&gt;"));
});
