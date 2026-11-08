import assert from "node:assert/strict";
import { test } from "node:test";

import { carriedComments } from "./reply-comment-carried.ts";
import { foldComments, type ReplyComment } from "../reply-comment-format.ts";

const FIRST: ReplyComment = { id: "c1", quote: "a line", comment: " fix this ", source: null };
const SECOND: ReplyComment = {
  id: "c2",
  quote: "b\nline",
  comment: "and this",
  source: { path: "src/a.ts", from: 3, to: 4 },
};
const THIRD: ReplyComment = { id: "c3", quote: "c", comment: "", source: null };

function ids(tray: readonly ReplyComment[], sent: string): string[] {
  return carriedComments(tray, sent).map((comment) => comment.id);
}

test("a comment is matched by content whatever its place in the tray", () => {
  const sent = foldComments("body", [SECOND]);

  assert.deepEqual(ids([FIRST, SECOND, THIRD], sent), ["c2"]);
});

test("a comment added before the sent ones is not carried", () => {
  const sent = foldComments("body", [FIRST, SECOND]);

  assert.deepEqual(ids([THIRD, FIRST, SECOND], sent), ["c1", "c2"]);
});

test("text without a comment block carries nothing", () => {
  assert.deepEqual(ids([FIRST], "plain steer"), []);
});
