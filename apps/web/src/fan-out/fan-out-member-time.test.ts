import assert from "node:assert/strict";
import { test } from "node:test";

import { memberTimeText } from "./fan-out-member-time.ts";

const START = "2026-10-26T10:00:00Z";

test("a running chat counts up from the group's start", () => {
  const now = Date.parse("2026-10-26T10:01:05Z");

  assert.equal(memberTimeText("running", START, START, now), "Running 1m 5s");
});

test("a finished chat shows how long it took, from start to its last activity", () => {
  const now = Date.parse("2026-10-26T12:00:00Z");

  assert.equal(memberTimeText("idle", START, "2026-10-26T10:02:14Z", now), "Took 2m 14s");
});

test("a time that cannot be read shows nothing instead of a wrong duration", () => {
  assert.equal(memberTimeText("idle", "not a time", START, Date.now()), null);
});
