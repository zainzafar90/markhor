import assert from "node:assert/strict";
import { test } from "node:test";

import {
  ageText,
  countsText,
  cutText,
  decisionText,
  durationText,
  mergeableText,
  reasonText,
  safeHttpUrl,
  shortSha,
} from "./pr-format.ts";

test("a url that is not http or https never becomes a link", () => {
  assert.equal(safeHttpUrl("javascript:alert(1)"), null);
  assert.equal(safeHttpUrl("data:text/html,x"), null);
  assert.equal(safeHttpUrl("not a url"), null);
  assert.equal(safeHttpUrl(null), null);
  assert.equal(safeHttpUrl("https://github.com/z/r/pull/1"), "https://github.com/z/r/pull/1");
});

test("a missing review decision reads unknown, not approved or none", () => {
  assert.equal(decisionText(null), "unknown");
  assert.equal(decisionText("not_required"), "No review required");
  assert.equal(decisionText("changes_requested"), "Changes requested");
});

test("an unknown mergeable state says unknown instead of guessing clean", () => {
  assert.equal(mergeableText("unknown"), "unknown");
  assert.equal(mergeableText("conflicting"), "Conflicts with base");
  assert.equal(mergeableText("clean"), "No conflicts");
});

test("null line counts read unknown, a zero count stays zero", () => {
  assert.equal(countsText(null, null, null), "unknown changes");
  assert.equal(countsText(0, 0, 0), "+0 −0 · 0 files");
  assert.equal(countsText(5, 2, 1), "+5 −2 · 1 file");
  assert.equal(countsText(5, 2, null), "+5 −2 · unknown files");
});

test("a short sha is seven characters and an empty one is unknown", () => {
  assert.equal(shortSha("3f9c2a71b0d84e5a96c1e7d2b4a8f0c35d6e1a92"), "3f9c2a7");
  assert.equal(shortSha(""), "unknown");
});

test("age text reads in minutes, hours and days and refuses a bad date", () => {
  const now = Date.parse("2026-10-26T12:00:00Z");

  assert.equal(ageText("2026-10-26T11:59:40Z", now), "just now");
  assert.equal(ageText("2026-10-26T11:30:00Z", now), "30 min ago");
  assert.equal(ageText("2026-10-26T09:00:00Z", now), "3 h ago");
  assert.equal(ageText("2026-10-23T12:00:00Z", now), "3 d ago");
  assert.equal(ageText("garbage", now), "unknown");
});

test("a check with no duration reads unknown and a long one reads minutes", () => {
  assert.equal(durationText(null), "unknown");
  assert.equal(durationText(400), "<1s");
  assert.equal(durationText(91_000), "1m 31s");
  assert.equal(durationText(12_000), "12s");
});

test("a cut list says both numbers and a whole list says nothing", () => {
  assert.equal(cutText("files", { shown: 500, total: 600 }), "showing 500 of 600 files");
  assert.equal(cutText("files", { shown: 3, total: 3 }), null);
});

test("every needs-you reason has plain words", () => {
  assert.equal(reasonText("checks_failing"), "Checks failing");
  assert.equal(reasonText("ready_to_merge"), "Ready to merge");
  assert.equal(reasonText(null), null);
});
