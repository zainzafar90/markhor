import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import { failedRunOf, planFailedRetry } from "./resend-failed-plan.ts";
import { retryFailedId } from "./resend-retry-id.ts";
import { createUnsentStore } from "./resend-unsent-store.ts";
import { finishResend } from "./resend-finish.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

const ORIGINAL = "01890a5d-ac96-774b-bcce-b302099a8057";
const DERIVED = "638368b8-c50e-80b2-a83d-e30c7bf5a7ab";

function prompt(extra: Partial<UserBlock> = {}): UserBlock {
  return {
    block_id: `cmd:${ORIGINAL}`,
    ordinal: 1,
    command_id: ORIGINAL,
    run_id: null,
    kind: "user_text",
    text: "hello",
    status: "failed",
    recovery: null,
    ...extra,
  };
}

test("a completed turn is a plain retry with its own fresh id", async () => {
  assert.deepEqual(
    planFailedRetry(prompt({ status: "completed" }), () => false),
    {
      kind: "plain",
    },
  );
  assert.equal(failedRunOf(prompt({ status: "completed" })), null);
});

test("a failed or interrupted turn rewinds and sends under the derived id", async () => {
  for (const status of ["failed", "interrupted"] as const) {
    assert.deepEqual(
      planFailedRetry(prompt({ status }), () => false),
      {
        kind: "rewind",
        sendId: DERIVED,
        original: ORIGINAL,
      },
    );
  }
});

test("a failed turn with files goes through the server instead of being refused", async () => {
  const files = [{ attachment_id: "a" }] as unknown as UserBlock["attachments"];

  assert.deepEqual(
    planFailedRetry(prompt({ attachments: files }), () => false),
    {
      kind: "server",
      original: ORIGINAL,
    },
  );
});

test("a retry already in the transcript is not undone by a second rewind", async () => {
  const plan = planFailedRetry(prompt(), (id) => id === `cmd:${DERIVED}`);

  assert.equal(plan.kind, "refused");
});

test("the stored record sends under the derived id on every attempt", async () => {
  const unsent = createUnsentStore(memoryStorage());
  const sendId = retryFailedId(ORIGINAL);
  const request = {
    command_id: "01890a5d-ac96-774b-bcce-b302099a8099",
    block_id: "b",
    expected: 1,
  };
  const held = unsent.begin("chat", null, request, sendId);
  const sent: string[] = [];

  assert.equal(held.record.sendId, DERIVED);

  finishResend(
    { unsent, send: (_text, id) => (sent.push(id), { kind: "sent" }) },
    "chat",
    held.record.id,
    "hello",
  );

  assert.deepEqual(sent, [DERIVED]);
});
