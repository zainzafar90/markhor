import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrDraftBody } from "../../contract/git/pull-request-draft-contract.ts";
import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";
import { emptyDraft } from "../write/pr-draft-model.ts";
import {
  addLineComment,
  FULL_REVIEW,
  MAX_REVIEW_COMMENTS,
  removeLineComment,
} from "./pr-review-draft.ts";

const HEAD = "a".repeat(40);
const NEXT = "b".repeat(40);

function comment(line: number, body = "note"): PrLineComment {
  return { path: "src/a.ts", line, start_line: null, side: "right", body };
}

function review(over: Partial<PrDraftBody> = {}): PrDraftBody {
  return { ...emptyDraft("review", null), ...over };
}

test("the first comment records the head the review was read against", () => {
  const out = addLineComment(review(), comment(3), HEAD);

  assert.ok(out.kind === "added");
  assert.equal(out.draft.head, HEAD);
  assert.equal(out.draft.line_comments.length, 1);
});

test("a later comment keeps the old head so a moved head is noticed at submit", () => {
  const first = addLineComment(review(), comment(3), HEAD);

  assert.ok(first.kind === "added");

  const second = addLineComment(first.draft, comment(4), NEXT);

  assert.ok(second.kind === "added");
  assert.equal(second.draft.head, HEAD);
});

test("the same comment added twice is kept once", () => {
  const first = addLineComment(review(), comment(3), HEAD);

  assert.ok(first.kind === "added");

  const again = addLineComment(first.draft, comment(3), HEAD);

  assert.ok(again.kind === "added");
  assert.equal(again.draft.line_comments.length, 1);
});

test("the 51st comment is refused with a message and the draft is unchanged", () => {
  const full = review({
    head: HEAD,
    line_comments: Array.from({ length: MAX_REVIEW_COMMENTS }, (_, at) => comment(at + 1)),
  });
  const out = addLineComment(full, comment(99), HEAD);

  assert.deepEqual(out, { kind: "full", message: FULL_REVIEW });
});

test("removing the last comment frees the head so the next one binds to the new head", () => {
  const first = addLineComment(review({ text: "keep me" }), comment(3), HEAD);

  assert.ok(first.kind === "added");

  const emptied = removeLineComment(first.draft, 0);

  assert.equal(emptied.head, null);
  assert.equal(emptied.text, "keep me");
});
