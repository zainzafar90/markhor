import assert from "node:assert/strict";
import { test } from "node:test";

import type { ConversationMarks } from "../contract/conversation/conversation-marks-contract.ts";
import { applyMark, isSnoozed, isUnread, seenTarget, snoozeUntil } from "./chat-marks.ts";

const NOW = new Date(2026, 9, 25, 15, 30).getTime();
const SEEN: ConversationMarks = { seen_seq: 10, pinned: false, snooze: null };

test("a chat is unread only when its output is newer than the shared seen point", () => {
  assert.equal(isUnread({ output_seq: 11, marks: SEEN }), true);
  assert.equal(isUnread({ output_seq: 10, marks: SEEN }), false);
  assert.equal(isUnread({ output_seq: 0, marks: { ...SEEN, seen_seq: 0 } }), false);
});

test("an open chat marks its newest output seen only while the page is visible", () => {
  assert.equal(seenTarget({ output_seq: 12, marks: SEEN }, true, 12), 12);
  assert.equal(seenTarget({ output_seq: 12, marks: SEEN }, false, 12), null);
  assert.equal(seenTarget({ output_seq: 10, marks: SEEN }, true, 12), null);
});

test("output the transcript hasn't loaded or shown yet isn't marked seen", () => {
  assert.equal(seenTarget({ output_seq: 12, marks: SEEN }, true, null), null);
  assert.equal(seenTarget({ output_seq: 12, marks: SEEN }, true, 11), null);
  assert.equal(seenTarget({ output_seq: 12, marks: SEEN }, true, 15), 12);
});

test("a snooze hides until newer output or its wake time, whichever comes first", () => {
  const untilActivity = { ...SEEN, snooze: { after_seq: 10, until: null } };
  const untilLater = { ...SEEN, snooze: { after_seq: 10, until: new Date(NOW + 1).toISOString() } };

  assert.equal(isSnoozed(untilActivity, 10, NOW), true);
  assert.equal(isSnoozed(untilActivity, 11, NOW), false);
  assert.equal(isSnoozed(untilLater, 10, NOW), true);
  assert.equal(isSnoozed(untilLater, 10, NOW + 1), false);
  assert.equal(isSnoozed(SEEN, 10, NOW), false);
});

test("an unreadable wake time shows the chat rather than hiding it forever", () => {
  assert.equal(isSnoozed({ ...SEEN, snooze: { after_seq: 10, until: "soon" } }, 10, NOW), false);
});

test("snooze presets land on the next hour, 9:00 tomorrow, or new activity", () => {
  assert.equal(snoozeUntil("hour", NOW), new Date(NOW + 60 * 60 * 1000).toISOString());
  assert.equal(snoozeUntil("tomorrow", NOW), new Date(2026, 9, 26, 9, 0).toISOString());
  assert.equal(snoozeUntil("activity", NOW), null);
});

test("the optimistic patch mirrors the server: seen never moves back", () => {
  assert.equal(applyMark(SEEN, { mark: "seen", seq: 4 }, 12).seen_seq, 10);
  assert.equal(applyMark(SEEN, { mark: "seen", seq: 12 }, 12).seen_seq, 12);
  assert.deepEqual(applyMark(SEEN, { mark: "snooze", until: null }, 12).snooze, {
    after_seq: 12,
    until: null,
  });
  assert.equal(
    applyMark(applyMark(SEEN, { mark: "pin", pinned: true }, 12), { mark: "wake" }, 12).pinned,
    true,
  );
});
