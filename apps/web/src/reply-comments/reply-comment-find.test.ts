import assert from "node:assert/strict";
import { test } from "node:test";

import { findQuotedReply, type ReplyRef } from "./reply-comment-find.ts";

function reply(id: string, ordinal: number, text: string): ReplyRef {
  return { blockId: id, ordinal, text };
}

test("a quote of rendered text finds the Markdown reply that holds it", () => {
  const replies = [reply("a", 1, "Use **bold** and `code` here.")];

  assert.deepEqual(findQuotedReply(replies, "bold and code here"), { blockId: "a", ordinal: 1 });
});

test("the newest reply wins when two hold the same words", () => {
  const replies = [reply("old", 1, "same words"), reply("new", 5, "same words")];

  assert.equal(findQuotedReply(replies, "same words")?.blockId, "new");
});

test("a quote cut with an ellipsis still matches by its start", () => {
  const replies = [reply("a", 1, "alpha beta gamma delta")];

  assert.equal(findQuotedReply(replies, "alpha beta…")?.blockId, "a");
});

test("a quote that matches nothing loaded returns null so no dead link shows", () => {
  assert.equal(findQuotedReply([reply("a", 1, "other")], "missing words"), null);
});

test("a quote with no letters never matches everything", () => {
  assert.equal(findQuotedReply([reply("a", 1, "text")], "…"), null);
});
