import assert from "node:assert/strict";
import { test } from "node:test";

import { foldComments, type ReplyComment } from "../../reply-comments/reply-comment-format.ts";
import { cleanupAfterStored } from "./steer-stored.ts";

const FIRST: ReplyComment = { id: "c1", quote: "a line", comment: "fix this", source: null };
const SECOND: ReplyComment = { id: "c2", quote: "b line", comment: "and this", source: null };

test("a comment added while the steer was in flight stays, the sent one leaves", () => {
  const sent = foldComments("body", [FIRST]);

  assert.deepEqual(cleanupAfterStored("body", true, [FIRST, SECOND], sent), {
    clearDraft: true,
    commentIds: ["c1"],
  });
});

test("an edited draft stays but the comments it carried leave the tray", () => {
  const sent = foldComments("body", [FIRST]);

  assert.deepEqual(cleanupAfterStored("body more", true, [FIRST], sent), {
    clearDraft: false,
    commentIds: ["c1"],
  });
  assert.equal(cleanupAfterStored("body", false, [FIRST], sent).clearDraft, false);
});
