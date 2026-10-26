import assert from "node:assert/strict";
import { test } from "node:test";

import { createMarkdownCache, sameInput } from "./markdown-cache.ts";
import { answerParseRequest } from "./markdown-protocol.ts";
import { parseMarkdown } from "./markdown-parse.ts";

test("the same text under another math setting is a different input, so a toggle re-parses", () => {
  const off = { text: "so $x$ here", streaming: false };
  const on = { ...off, singleDollar: true };

  assert.equal(sameInput(off, on), false);
  assert.equal(sameInput(off, { ...off, singleDollar: false }), true);
});

test("the cache keeps one tree per math setting", () => {
  const cache = createMarkdownCache();
  const input = { text: "$x$", streaming: false };
  const off = parseMarkdown(input.text, false);
  const on = parseMarkdown(input.text, false, { singleDollar: true });

  cache.put(input, off, 10, "a");
  cache.put({ ...input, singleDollar: true }, on, 10, "b");

  assert.equal(cache.get(input), off);
  assert.equal(cache.get({ ...input, singleDollar: true }), on);
});

test("the worker answer follows the request's math setting", () => {
  const answer = answerParseRequest({
    id: 1,
    text: "so $x$ ok",
    streaming: false,
    singleDollar: true,
  });

  assert.equal(answer.kind, "parsed");
  assert.ok(answer.kind === "parsed" && JSON.stringify(answer.doc).includes('"math"'));
});
