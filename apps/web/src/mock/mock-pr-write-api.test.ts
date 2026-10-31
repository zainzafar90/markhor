import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrDraftBody } from "../contract/git/pull-request-draft-contract.ts";
import { createMockApi } from "./mock-api.ts";

const PROJECT = "01920000-0000-7000-8000-000000001001";
const BUSY = 12;
const HEAD = "c".repeat(40);

test("a posted comment shows in the next read of the conversation", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const sent = await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "comment", body: "Thanks, fixed." },
  });
  const detail = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(sent.kind === "ok" && detail.kind === "ok");
  assert.ok(detail.value.conversation.state === "ready");
  assert.ok(detail.value.conversation.data.comments.some((each) => each.body === "Thanks, fixed."));
});

test("a write at an old head is refused as pr_head_moved and changes nothing", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const sent = await api.writePr(PROJECT, {
    number: BUSY,
    head: "f".repeat(40),
    write: { kind: "comment", body: "late" },
  });
  const detail = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(sent.kind === "rejected" && detail.kind === "ok");
  assert.equal(sent.error.error, "pr_head_moved");
  assert.ok(detail.value.conversation.state === "ready");
  assert.ok(!detail.value.conversation.data.comments.some((each) => each.body === "late"));
});

test("resolving a thread marks it resolved on the next read", async () => {
  const api = createMockApi({ stepDelayMs: 0 });

  await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "resolve", thread_id: "t-open", resolved: true },
  });

  const detail = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(detail.kind === "ok" && detail.value.conversation.state === "ready");
  assert.equal(
    detail.value.conversation.data.threads.find((t) => t.id === "t-open")?.resolved,
    true,
  );
});

test("a draft saved for a thread is listed again and gone after discard", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const draft: PrDraftBody = {
    kind: "reply",
    thread_id: "t-open",
    text: "Agreed.",
    verdict: null,
    head: null,
    line_comments: [],
  };
  const saved = await api.putPrDraft(PROJECT, BUSY, draft);
  const gone = await api.discardPrDraft(PROJECT, BUSY, { kind: "reply", thread_id: "t-open" });

  assert.ok(saved.kind === "ok" && gone.kind === "ok");
  assert.equal(saved.value.drafts[0]?.draft.text, "Agreed.");
  assert.equal(gone.value.drafts.length, 0);
});

test("the server drops the draft of a posted comment, as the real one does", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const draft: PrDraftBody = {
    kind: "comment",
    thread_id: null,
    text: "Thanks.",
    verdict: null,
    head: null,
    line_comments: [],
  };

  const saved = await api.putPrDraft(PROJECT, BUSY, draft);

  assert.ok(saved.kind === "ok");
  await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "comment", body: "Thanks." },
    draft_revision: saved.value.drafts[0]?.revision ?? 0,
  });

  const left = await api.getPrDrafts(PROJECT, BUSY);

  assert.ok(left.kind === "ok");
  assert.equal(left.value.drafts.length, 0);
});

test("a newer save of the same words survives the send of the older revision", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const draft: PrDraftBody = {
    kind: "comment",
    thread_id: null,
    text: "Same.",
    verdict: null,
    head: null,
    line_comments: [],
  };
  const first = await api.putPrDraft(PROJECT, BUSY, draft);

  await api.putPrDraft(PROJECT, BUSY, draft);
  assert.ok(first.kind === "ok");
  await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "comment", body: "Same." },
    draft_revision: first.value.drafts[0]?.revision ?? 0,
  });

  const left = await api.getPrDrafts(PROJECT, BUSY);

  assert.ok(left.kind === "ok");
  assert.equal(left.value.drafts.length, 1);
});
