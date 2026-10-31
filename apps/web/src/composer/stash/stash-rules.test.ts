import assert from "node:assert/strict";
import { test } from "node:test";

import type { StashSummary } from "../../contract/conversation/draft-stash-contract.ts";
import {
  STASH_MAX_BYTES,
  oldestIfFull,
  restoredText,
  savedAgo,
  shortPreview,
  stashRefusal,
} from "./stash-rules.ts";

const entry = (preview: string): StashSummary => ({
  stash_id: "01920000-0000-7000-8000-00000000f001",
  preview,
  bytes: preview.length,
  saved_at: "2026-10-25T12:00:00Z",
});

test("restore into an empty box puts the text back as it was", () => {
  assert.equal(restoredText("", "parked"), "parked");
  assert.equal(restoredText("  \n", "parked"), "parked");
});

test("restore into a draft appends after a blank line and never overwrites", () => {
  assert.equal(restoredText("typing now\n", "parked"), "typing now\n\nparked");
});

test("an empty or oversized draft is refused before any request", () => {
  assert.equal(stashRefusal("  "), "Nothing to stash yet");
  assert.match(stashRefusal("é".repeat(STASH_MAX_BYTES / 2 + 1)) ?? "", /at most 1024 KiB/);
  assert.equal(stashRefusal("a".repeat(STASH_MAX_BYTES)), null);
});

test("a full stash names the oldest entry a save would drop", () => {
  const entries = [entry("new"), entry("old")];

  assert.equal(oldestIfFull({ environment_id: "e", entries, limit: 2 })?.preview, "old");
  assert.equal(oldestIfFull({ environment_id: "e", entries, limit: 3 }), null);
  assert.equal(oldestIfFull(undefined), null);
});

test("previews fold to one short line and times read as ago", () => {
  assert.equal(shortPreview("a\n\nb", 10), "a b");
  assert.equal(shortPreview("x".repeat(60), 10), `${"x".repeat(9)}…`);
  assert.equal(savedAgo("2026-10-25T12:00:00Z", Date.parse("2026-10-25T12:05:00Z")), "5 min ago");
});
