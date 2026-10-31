import assert from "node:assert/strict";
import { test } from "node:test";

import {
  createSaveTimer,
  displayedRevision,
  editsAfterSend,
  emptyDraft,
  findDraft,
  isEmptyDraft,
} from "./pr-draft-model.ts";

test("a draft with only spaces is empty, so it is dropped instead of saved", () => {
  assert.equal(isEmptyDraft({ ...emptyDraft("comment", null), text: "  \n" }), true);
  assert.equal(isEmptyDraft({ ...emptyDraft("comment", null), text: "hi" }), false);
});

test("a review with only a line comment is not empty, so the comment survives a reload", () => {
  const line = { path: "a.ts", line: 3, start_line: null, side: "right", body: "x" } as const;

  assert.equal(
    isEmptyDraft({ ...emptyDraft("review", null), line_comments: [{ ...line }] }),
    false,
  );
});

test("replies to two threads are two drafts found by their own thread", () => {
  const a = { ...emptyDraft("reply", "T1"), text: "one" };
  const b = { ...emptyDraft("reply", "T2"), text: "two" };
  const drafts = [
    { updated_at: "x", revision: 1, draft: a },
    { updated_at: "x", revision: 1, draft: b },
  ];

  assert.equal(findDraft(drafts, "reply", "T2")?.text, "two");
  assert.equal(findDraft(drafts, "comment", null), null);
});

test("typing saves once after the pause, not once per key", async () => {
  let saves = 0;
  const timer = createSaveTimer(() => (saves += 1), 20);

  timer.touch();
  timer.touch();
  timer.touch();
  await new Promise((resolve) => setTimeout(resolve, 60));

  assert.equal(saves, 1);
});

test("flush saves a pending edit now and a second flush saves nothing", () => {
  let saves = 0;
  const timer = createSaveTimer(() => (saves += 1), 10_000);

  timer.touch();
  timer.flush();
  timer.flush();

  assert.equal(saves, 1);
});

test("edits made after the send began are kept, none means the draft can clear", () => {
  assert.equal(editsAfterSend(4, 4), false);
  assert.equal(editsAfterSend(5, 4), true);
});

test("a draft being edited names the revision it was built on, not a newer refresh", () => {
  assert.equal(displayedRevision(true, 3, 7), 3);
  assert.equal(displayedRevision(false, 3, 7), 7);
  assert.equal(displayedRevision(true, null, 7), null);
});
