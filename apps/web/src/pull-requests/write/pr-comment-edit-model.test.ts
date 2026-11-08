import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrComment } from "../../contract/git/pull-request-conversation-contract.ts";
import {
  autoMergeWrite,
  canEditComment,
  commentEditWrite,
  editText,
  likeWrite,
} from "./pr-comment-edit-model.ts";

function comment(over: Partial<PrComment>): PrComment {
  return {
    id: "5001",
    author: "zain",
    bot: false,
    body: "first",
    body_cut: false,
    created_at: "2026-10-26T08:30:00Z",
    url: null,
    can_edit: true,
    ...over,
  };
}

test("only a comment the host lets us edit and that is whole can be edited", () => {
  assert.equal(canEditComment(comment({})), true);
  assert.equal(canEditComment(comment({ can_edit: false })), false);
  assert.equal(canEditComment(comment({ can_edit: undefined })), false);
  assert.equal(canEditComment(comment({ body_cut: true })), false);
});

test("a changed body becomes an edit write with the text trimmed", () => {
  assert.deepEqual(commentEditWrite(comment({}), "  second \n"), {
    kind: "edit_comment",
    comment_id: "5001",
    body: "second",
  });
});

test("an unchanged, empty or forbidden edit writes nothing", () => {
  assert.equal(commentEditWrite(comment({}), "first "), null);
  assert.equal(commentEditWrite(comment({}), "  "), null);
  assert.equal(commentEditWrite(comment({ can_edit: false }), "second"), null);
});

test("a like is a thumbs up and auto merge leaves the method to the server", () => {
  assert.deepEqual(likeWrite(comment({})), {
    kind: "react",
    comment_id: "5001",
    content: "thumbs_up",
  });
  assert.deepEqual(autoMergeWrite(true), { kind: "auto_merge", enabled: true, method: null });
  assert.deepEqual(autoMergeWrite(false), { kind: "auto_merge", enabled: false, method: null });
});

test("untouched edit text follows the current body, typed text stays", () => {
  assert.equal(editText(null, comment({ body: "newer" })), "newer");
  assert.equal(editText("mine", comment({ body: "newer" })), "mine");
});
