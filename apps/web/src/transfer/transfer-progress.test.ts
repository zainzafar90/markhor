import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import type { TransferState, TransferView } from "../contract/transfer/transfer-contract.ts";
import { POLL_MS, RESOLVE_MS, pollStep } from "./transfer-poll.ts";
import { progressView, recoveryNote } from "./transfer-progress.ts";
import { readFailure, startFailure, startOutcome } from "./transfer-start-outcome.ts";
import { viewIn } from "./transfer-test-kit.ts";

function text(state: TransferState) {
  return progressView(viewIn(state), "Mac");
}

test("each state reads in plain words, with the one action it offers", () => {
  assert.deepEqual(text("preflight"), { text: "Checking…", tone: "busy", action: null });
  assert.deepEqual(text("locked"), { text: "Moving to Mac…", tone: "busy", action: null });
  assert.deepEqual(text("copied"), { text: "Copying to Mac…", tone: "busy", action: null });
  assert.deepEqual(text("committed"), { text: "Moved to Mac", tone: "done", action: "open" });
  assert.deepEqual(text("unknown"), {
    text: "Waiting for Mac to finish the move",
    tone: "waiting",
    action: "cancel",
  });
});

test("a failed move shows its reason and offers Try again", () => {
  const failed = progressView(viewIn("failed", "the patch did not apply"), "Mac");

  assert.deepEqual(failed, {
    text: "The move failed: the patch did not apply",
    tone: "failed",
    action: "try-again",
  });
  assert.ok(progressView(viewIn("failed"), "Mac").text.includes("no reason was given"));
});

test("an open move is polled every second and a settled one stops", () => {
  const now = 50_000;

  assert.equal(POLL_MS, 1_000);

  for (const state of ["preflight", "locked", "copied"] as const) {
    assert.equal(pollStep({ view: viewIn(state), now, lastResolveAt: null }), "poll");
  }

  for (const state of ["committed", "failed"] as const) {
    assert.equal(pollStep({ view: viewIn(state), now, lastResolveAt: null }), "stop");
  }
});

test("an unknown move asks the hub to resolve at once, then every ten seconds", () => {
  const view = viewIn("unknown");

  assert.equal(pollStep({ view, now: 1_000, lastResolveAt: null }), "resolve");
  assert.equal(pollStep({ view, now: 1_000 + RESOLVE_MS - 1, lastResolveAt: 1_000 }), "poll");
  assert.equal(pollStep({ view, now: 1_000 + RESOLVE_MS, lastResolveAt: 1_000 }), "resolve");
});

function rejected(error: "move_refused" | "transfer_id_conflict" | "not_found", message: string) {
  const result: ApiResult<TransferView> = {
    kind: "rejected",
    status: 409,
    error: { environment_id: null, error, message },
    retryAfterMs: null,
  };

  return result;
}

test("an accepted start and its replay both start tracking", () => {
  const view = viewIn("preflight");

  assert.deepEqual(startOutcome({ kind: "ok", status: 202, value: view }), {
    kind: "tracking",
    view,
  });
  assert.equal(startOutcome({ kind: "ok", status: 200, value: view }).kind, "tracking");
});

function failure(result: ApiResult<TransferView>): { message: string; keepId: boolean } {
  const outcome = startOutcome(result);

  assert.ok(outcome.kind === "failed", "expected a failed start");

  return { message: outcome.message, keepId: outcome.keepId };
}

test("a rejected start gives up the transfer id, and says why", () => {
  assert.deepEqual(failure(rejected("move_refused", "Add this repo on mac first")), {
    message: "Add this repo on mac first.",
    keepId: false,
  });
  assert.deepEqual(failure(rejected("transfer_id_conflict", "used")), {
    message: "That move was already used. Try again.",
    keepId: false,
  });
  assert.equal(failure(rejected("not_found", "gone")).keepId, false);
});

test("a lost reply keeps the transfer id so the retry is the same move", () => {
  const lost = failure({ kind: "unknown", reason: "request timed out" });

  assert.equal(lost.keepId, true);
  assert.equal(
    lost.message,
    "No reply from the hub. The move may have started; trying again is safe.",
  );
});

test("only a resumed move the hub cannot read opens recovery", () => {
  assert.equal(recoveryNote("the hub did not answer", "t1"), "the hub did not answer");
  assert.equal(recoveryNote("the hub did not answer", null), null);
  assert.equal(recoveryNote(null, "t1"), null);
});

function noteOf(run: ReturnType<typeof readFailure>): string | null {
  return recoveryNote(run.message, run.recover);
}

test("a failed read of the resumed move recovers that move's own id", () => {
  const run = readFailure("old", "the hub did not answer");

  assert.equal(run.recover, "old");
  assert.equal(noteOf(run), "the hub did not answer");
});

test("a replacement that fails to start never offers recovery of the previous move", () => {
  const run = startFailure("could not start");

  assert.equal(run.recover, null);
  assert.equal(noteOf(run), null);
});
