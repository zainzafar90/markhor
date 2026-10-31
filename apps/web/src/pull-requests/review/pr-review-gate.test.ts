import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrDraftBody } from "../../contract/git/pull-request-draft-contract.ts";
import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";
import { emptyDraft } from "../write/pr-draft-model.ts";
import { gateReason, movedComments, reviewWrite } from "./pr-review-gate.ts";

const HEAD = "a".repeat(40);

function line(at: number, over: Partial<PrLineComment> = {}): PrLineComment {
  return { path: "src/a.ts", line: at, start_line: null, side: "right", body: "x", ...over };
}

function review(over: Partial<PrDraftBody> = {}): PrDraftBody {
  return { ...emptyDraft("review", null), head: HEAD, ...over };
}

test("an approval needs nothing else", () => {
  assert.equal(gateReason("approve", "", 0), null);
});

test("a plain comment review with no summary and no line comment is refused", () => {
  assert.match(gateReason("comment", "  ", 0) ?? "", /summary or a line comment/);
});

test("requesting changes with only a summary is allowed", () => {
  assert.equal(gateReason("request_changes", "Fix the race.", 0), null);
});

test("requesting changes with only a line comment is allowed", () => {
  assert.equal(gateReason("request_changes", "", 1), null);
});

test("no comments are listed while the head is the one the review was read against", () => {
  assert.equal(movedComments(review({ line_comments: [line(3)] }), HEAD), null);
});

test("a moved head lists each pending comment by its place", () => {
  const draft = review({ line_comments: [line(3), line(9, { start_line: 7, path: "b.ts" })] });

  assert.deepEqual(movedComments(draft, "b".repeat(40)), ["src/a.ts:3", "b.ts:7-9"]);
});

test("a review with no comments never asks about a moved head", () => {
  assert.equal(movedComments(review({ text: "ok" }), "b".repeat(40)), null);
});

test("the write carries the chosen verdict, the trimmed summary and every line comment", () => {
  const draft = review({
    text: " Two things. ",
    verdict: "request_changes",
    line_comments: [line(3)],
  });

  assert.deepEqual(reviewWrite(draft), {
    kind: "review",
    verdict: "request_changes",
    summary: "Two things.",
    comments: [line(3)],
  });
});

test("no verdict chosen sends a comment review and a blank summary sends null", () => {
  const write = reviewWrite(review({ text: "  ", line_comments: [line(3)] }));

  assert.equal(write.verdict, "comment");
  assert.equal(write.summary, null);
});
