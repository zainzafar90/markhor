import assert from "node:assert/strict";
import { test } from "node:test";

import type { ConversationMarks } from "../contract/conversation/conversation-marks-contract.ts";
import { shownThrough, type TranscriptPhase } from "../transcript/run/transcript-phase.ts";
import { applyMark, isSnoozed, isUnread, seenTarget, snoozeUntil } from "./chat-marks.ts";

const NOW = new Date(2026, 9, 25, 15, 30).getTime();
const SEEN: ConversationMarks = { seen_seq: 10, pinned: false, snooze: null };

test("a chat is unread only when its output is newer than the shared seen point", () => {
  assert.equal(isUnread({ output_seq: 11, marks: SEEN }), true);
  assert.equal(isUnread({ output_seq: 10, marks: SEEN }), false);
  assert.equal(isUnread({ output_seq: 0, marks: { ...SEEN, seen_seq: 0 } }), false);
});

test("an open chat marks its newest output seen only while the page is visible", () => {
  assert.equal(seenTarget({ output_seq: 12, marks: SEEN }, true, true), 12);
  assert.equal(seenTarget({ output_seq: 12, marks: SEEN }, false, true), null);
  assert.equal(seenTarget({ output_seq: 10, marks: SEEN }, true, true), null);
});

test("output the transcript hasn't loaded or shown yet isn't marked seen", () => {
  assert.equal(seenTarget({ output_seq: 12, marks: SEEN }, true, false), null);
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

const LATEST: TranscriptPhase = {
  kind: "ready",
  hasOlder: false,
  older: { kind: "idle" },
  window: "latest",
};

test("output counts as shown once the live window has applied its seq", () => {
  assert.equal(shownThrough(LATEST, 12, 12), true);
  assert.equal(shownThrough(LATEST, 15, 12), true);
  assert.equal(shownThrough(LATEST, 11, 12), false);
});

test("a loading, syncing or history window shows no live output", () => {
  assert.equal(shownThrough({ kind: "loading" }, 15, 12), false);
  assert.equal(shownThrough({ kind: "syncing" }, 15, 12), false);
  assert.equal(shownThrough({ ...LATEST, window: "history" }, 15, 12), false);
});
