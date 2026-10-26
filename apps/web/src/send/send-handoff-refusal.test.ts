import assert from "node:assert/strict";
import { test } from "node:test";

import { onlyState, setup } from "./send-outbox-harness.ts";
import { sendNeedsEdit } from "./send-entry.ts";
import { CONVERSATION, ENVIRONMENT, rejected, scriptedApi, settle } from "./send-test-kit.ts";

test("a send refused as too long to hand over stays rejected and is never retried", async () => {
  const api = scriptedApi([() => rejected(422, "handoff_too_long")]);
  const { outbox, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  await clock.advance(60_000);

  const entry = outbox.entries()[0];

  assert.equal(onlyState(outbox), "rejected");
  assert.equal(api.calls.length, 1);
  assert.ok(entry?.kind === "pending");
  assert.equal(sendNeedsEdit(entry.state), true);
});

test("only a handoff refusal asks for an edit, since sending the same text again fails again", () => {
  assert.equal(sendNeedsEdit({ kind: "rejected", code: "invalid", message: "x" }), false);
  assert.equal(sendNeedsEdit({ kind: "sending", attempt: 0 }), false);
});

test("a send refused as stale or running reports the conflict and drops nothing silently", async () => {
  const api = scriptedApi([() => rejected(409, "switch_stale")]);
  const { outbox } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();

  assert.equal(onlyState(outbox), "rejected");
});
