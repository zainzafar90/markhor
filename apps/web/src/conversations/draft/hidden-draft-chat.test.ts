import assert from "node:assert/strict";
import { test } from "node:test";

import type { ConversationSummary } from "../../contract/conversation/conversation-contract.ts";
import { isHiddenDraft, withoutDrafts, type DraftRecord } from "./hidden-draft-chat.ts";

const blank = {
  conversation_id: "c1",
  title: "New chat",
  status: "idle",
  archived: false,
  output_seq: 0,
  marks: { seen_seq: 0, pinned: false, snooze: null },
} as ConversationSummary;

const record = (created: string[], sent: string[] = []): DraftRecord => ({
  created: (id) => created.includes(id),
  sent: (id) => sent.includes(id),
});

const hidden = (over: Partial<ConversationSummary>, rec = record(["c1"])): boolean =>
  isHiddenDraft({ ...blank, ...over } as ConversationSummary, rec);

test("an untouched chat made here is hidden", () => {
  assert.equal(hidden({}), true);
});

test("chats not made here stay visible", () => {
  assert.equal(hidden({}, record([])), false);
});

test("a sent chat is visible", () => {
  assert.equal(hidden({}, record(["c1"], ["c1"])), false);
});

test("running, output, archived, renamed, pinned stay visible", () => {
  assert.equal(hidden({ status: "running" }), false);
  assert.equal(hidden({ status: "queued" }), false);
  assert.equal(hidden({ output_seq: 3 }), false);
  assert.equal(hidden({ archived: true }), false);
  assert.equal(hidden({ title: "Fix bug" }), false);
  assert.equal(hidden({ marks: { seen_seq: 0, pinned: true, snooze: null } }), false);
});

test("a failed run outcome stays visible", () => {
  assert.equal(hidden({ last_run_outcome: { kind: "failed" } } as never), false);
});

test("withoutDrafts keeps null as not loaded", () => {
  assert.equal(withoutDrafts(undefined, record([])), null);
  assert.deepEqual(withoutDrafts([blank], record(["c1"])), []);
});
