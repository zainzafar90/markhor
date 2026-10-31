import assert from "node:assert/strict";
import { test } from "node:test";

import { isMemberActive, runningTimeText, tookTimeText } from "./chat-group-member-time.ts";

const START = "2026-10-26T10:00:00Z";

test("a running chat counts up from the group's start", () => {
  const now = Date.parse("2026-10-26T10:01:05Z");

  assert.equal(runningTimeText(START, now), "Running 1m 5s");
});

test("a finished chat shows how long it took, from start to its last activity", () => {
  assert.equal(tookTimeText(START, "2026-10-26T10:02:14Z"), "Took 2m 14s");
});

test("a time that cannot be read shows nothing instead of a wrong duration", () => {
  assert.equal(tookTimeText("not a time", START), null);
  assert.equal(runningTimeText("not a time", Date.now()), null);
});

test("running and queued chats are active, settled ones are not", () => {
  assert.equal(isMemberActive("running"), true);
  assert.equal(isMemberActive("queued"), true);
  assert.equal(isMemberActive("idle"), false);
});
