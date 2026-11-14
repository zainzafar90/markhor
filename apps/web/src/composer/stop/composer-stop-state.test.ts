import assert from "node:assert/strict";
import { test } from "node:test";

import type { OutboxEntry } from "../../send/send-entry.ts";
import { interruptCommand, pendingSend } from "../../send/send-entry.ts";
import {
  interruptStateFor,
  STOP_PENDING_MAX_MS,
  stopFailureText,
  stopPhase,
} from "./composer-stop-state.ts";

const SENDING = { kind: "sending", attempt: 0 } as const;

test("no press means idle", () => {
  assert.equal(stopPhase({ stoppedAt: null, now: 5, interrupt: null }), "idle");
});

test("pressed and waiting is pending, even before the entry shows", () => {
  assert.equal(stopPhase({ stoppedAt: 0, now: 500, interrupt: null }), "pending");
  assert.equal(stopPhase({ stoppedAt: 0, now: 500, interrupt: SENDING }), "pending");
});

test("a refusal restores the button at once", () => {
  const interrupt = { kind: "rejected", code: "unsupported", message: "no" } as const;

  assert.equal(stopPhase({ stoppedAt: 0, now: 100, interrupt }), "refused");
});

test("no answer in time restores it as a timeout", () => {
  assert.equal(
    stopPhase({ stoppedAt: 0, now: STOP_PENDING_MAX_MS - 1, interrupt: SENDING }),
    "pending",
  );
  assert.equal(
    stopPhase({ stoppedAt: 0, now: STOP_PENDING_MAX_MS, interrupt: SENDING }),
    "timed_out",
  );
});

test("failure copy exists only for a failed stop", () => {
  assert.equal(stopFailureText("pending"), null);
  assert.equal(stopFailureText("idle"), null);
  assert.ok(stopFailureText("refused"));
  assert.ok(stopFailureText("timed_out"));
});

test("the interrupt entry is found by its run", () => {
  const entry: OutboxEntry = {
    ...pendingSend("c", "e", null, interruptCommand("k", "run-1", "e")),
    state: SENDING,
  };

  assert.deepEqual(interruptStateFor([entry], "run-1"), SENDING);
  assert.equal(interruptStateFor([entry], "run-2"), null);
  assert.equal(interruptStateFor([], null), null);
});
