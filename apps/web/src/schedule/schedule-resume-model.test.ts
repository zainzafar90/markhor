import assert from "node:assert/strict";
import { test } from "node:test";

import { taskFixture } from "./schedule-fixture.ts";
import {
  offerFor,
  resumeLabel,
  resumeView,
  usageLimitNote,
  usageLimitResetAt,
} from "./schedule-resume-model.ts";

const OFFER = { run_id: "r1", resets_at: "2026-10-27T14:20:00Z" };
const SCHEDULED = taskFixture({
  schedule: { kind: "once", at: "2026-10-27T14:20" },
  time_zone: "UTC",
  next_due_at: "2026-10-27T14:20:00Z",
});
const IDLE = { kind: "idle" } as const;

test("the button names the reset time in the person's clock", () => {
  assert.equal(resumeLabel(OFFER, "UTC"), "Resume at reset (14:20)");
  assert.equal(resumeLabel(OFFER, "Asia/Tokyo"), "Resume at reset (23:20)");
});

const BEFORE = Date.parse("2026-10-27T12:00:00Z");

test("the retry row shows the reset time for the run the offer names", () => {
  assert.equal(usageLimitResetAt(OFFER, "r1", BEFORE), OFFER.resets_at);
});

test("another run, no offer or a passed reset shows no reset time", () => {
  assert.equal(usageLimitResetAt(OFFER, "r2", BEFORE), null);
  assert.equal(usageLimitResetAt(null, "r1", BEFORE), null);
  assert.equal(usageLimitResetAt(OFFER, "r1", Date.parse("2026-10-27T16:00:00Z")), null);
  assert.equal(usageLimitResetAt({ ...OFFER, resets_at: "soon" }, "r1", BEFORE), null);
});

test("the note names the reset clock time", () => {
  assert.equal(usageLimitNote(OFFER.resets_at, "UTC"), "Usage limit resets at 14:20");
});

test("an offer applies only to the run it was made for, so older rows get no button", () => {
  assert.deepEqual(offerFor({ environment_id: "e", offer: OFFER }, "r1"), OFFER);
  assert.equal(offerFor({ environment_id: "e", offer: OFFER }, "r0"), null);
});

test("no offer from the server means no button", () => {
  assert.equal(offerFor({ environment_id: "e", offer: null }, "r1"), null);
});

test("with an offer and nothing made yet the view offers the button", () => {
  assert.deepEqual(resumeView({ offer: OFFER, task: null, command: IDLE }, "UTC"), {
    kind: "offer",
    label: "Resume at reset (14:20)",
    pending: false,
    error: null,
  });
});

test("while the request is out the button is pending, so a second click cannot double it", () => {
  const view = resumeView({ offer: OFFER, task: null, command: { kind: "pending" } }, "UTC");

  assert.equal(view.kind === "offer" && view.pending, true);
});

test("a failed request keeps the button and says why, so the person can retry", () => {
  const command = { kind: "failed", message: "request timed out" } as const;
  const view = resumeView({ offer: OFFER, task: null, command }, "UTC");

  assert.equal(view.kind === "offer" && view.error, "request timed out");
});

test("once the task exists the view shows it as scheduled, whatever the offer says", () => {
  const view = resumeView({ offer: null, task: SCHEDULED, command: IDLE }, "UTC");

  assert.deepEqual(view, {
    kind: "scheduled",
    label: "Resumes at 14:20",
    pending: false,
    error: null,
  });
});

test("a failed cancel is shown on the scheduled line, so the task is not assumed gone", () => {
  const command = { kind: "failed", message: "could not delete" } as const;
  const view = resumeView({ offer: null, task: SCHEDULED, command }, "UTC");

  assert.equal(view.kind === "scheduled" && view.error, "could not delete");
});

test("no offer and no task shows nothing", () => {
  assert.deepEqual(resumeView({ offer: null, task: null, command: IDLE }, "UTC"), {
    kind: "hidden",
  });
});

test("a resume armed elsewhere or by auto-resume shows as scheduled at its own time", () => {
  const armed = { ...OFFER, armed: { task_id: "t1", resumes_at: "2026-10-27T14:21:00Z" } };
  const view = resumeView({ offer: armed, task: null, command: IDLE }, "UTC");

  assert.deepEqual(view, {
    kind: "scheduled",
    label: "Resumes at 14:21",
    pending: false,
    error: null,
  });
});
