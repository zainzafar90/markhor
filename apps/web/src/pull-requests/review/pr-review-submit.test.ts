import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrDraftBody } from "../../contract/git/pull-request-draft-contract.ts";
import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";
import { createMockApi } from "../../mock/mock-api.ts";
import { emptyDraft } from "../write/pr-draft-model.ts";
import { reviewWrite } from "./pr-review-gate.ts";

const PROJECT = "01920000-0000-7000-8000-000000001001";
const BUSY = 12;
const HEAD = "c".repeat(40);

function line(at: number): PrLineComment {
  return { path: "src/share.ts", line: at, start_line: null, side: "right", body: `note ${at}` };
}

function draft(): PrDraftBody {
  return {
    ...emptyDraft("review", null),
    head: HEAD,
    text: "Three things.",
    verdict: "request_changes",
    line_comments: [line(1), line(2), line(3)],
  };
}

test("a review with 3 line comments is one write call pinned to the shown head", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  let calls = 0;
  const write = api.writePr;
  api.writePr = (...args) => {
    calls += 1;

    return write(...args);
  };

  const sent = await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: reviewWrite(draft()),
  });

  assert.ok(sent.kind === "ok");
  assert.equal(calls, 1);
  assert.equal(sent.value.head, HEAD);

  const detail = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(detail.kind === "ok" && detail.value.conversation.state === "ready");
  assert.equal(detail.value.conversation.data.reviews.at(-1)?.verdict, "changes_requested");
  assert.equal(
    detail.value.conversation.data.threads.filter((t) => t.comments[0]?.body.startsWith("note"))
      .length,
    3,
  );
});

test("a review sent at a head that moved is refused and nothing is posted", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const sent = await api.writePr(PROJECT, {
    number: BUSY,
    head: "f".repeat(40),
    write: reviewWrite(draft()),
  });
  const detail = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(sent.kind === "rejected" && sent.error.error === "pr_head_moved");
  assert.ok(detail.kind === "ok" && detail.value.conversation.state === "ready");
  assert.equal(detail.value.conversation.data.reviews.length, 1);
});
