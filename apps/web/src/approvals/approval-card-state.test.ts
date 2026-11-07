import assert from "node:assert/strict";
import { test } from "node:test";

import { approvalCardView } from "./approval-card-state.ts";

test("a session allow reads as Allowed for session", () => {
  assert.deepEqual(approvalCardView("allowed_session", { kind: "idle" }), {
    kind: "resolved",
    status: "allowed_session",
    label: "Allowed for session",
  });
});

test("the server status wins over a stale local answer", () => {
  const stale = { kind: "decided", status: "allowed" } as const;

  assert.equal(approvalCardView("denied", stale).kind, "resolved");
  assert.deepEqual(approvalCardView("denied", stale), {
    kind: "resolved",
    status: "denied",
    label: "Denied",
  });
});

test("a pending card with no local answer still shows buttons", () => {
  assert.deepEqual(approvalCardView("pending", { kind: "idle" }), {
    kind: "pending",
    sending: null,
    error: null,
  });
});
