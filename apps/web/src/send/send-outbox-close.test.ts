import assert from "node:assert/strict";
import { test } from "node:test";

import type { SubmitCommand } from "../contract/run/command-contract.ts";
import type { AcceptedReply } from "../contract/conversation/reply-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { createOutbox } from "./send-outbox.ts";
import {
  CONVERSATION,
  ENVIRONMENT,
  manualClock,
  memoryStorage,
  settle,
  UNKNOWN,
} from "./send-test-kit.ts";

function heldApi() {
  const calls: SubmitCommand[] = [];
  const replies: Array<(result: ApiResult<AcceptedReply>) => void> = [];

  return {
    calls,
    answer: (result: ApiResult<AcceptedReply>) => replies.forEach((reply) => reply(result)),
    api: {
      submitCommand(_conversation: string, body: SubmitCommand): Promise<ApiResult<AcceptedReply>> {
        calls.push(body);
        return new Promise((resolve) => replies.push(resolve));
      },
    },
  };
}

function outboxWith(api: ReturnType<typeof heldApi>["api"]) {
  const clock = manualClock();
  const outbox = createOutbox({
    api,
    storage: memoryStorage(),
    clock,
    onUnauthorized: () => undefined,
    onRefresh: () => undefined,
  });

  return { outbox, clock };
}

test("a send in flight when the outbox closes never retries", async () => {
  const held = heldApi();
  const { outbox, clock } = outboxWith(held.api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  assert.equal(held.calls.length, 1);

  outbox.close();
  held.answer(UNKNOWN);
  await settle();
  await clock.advance(60_000);

  assert.equal(held.calls.length, 1);
});

test("a closed outbox queues nothing and posts nothing", async () => {
  const held = heldApi();
  const { outbox } = outboxWith(held.api);

  outbox.close();
  outbox.send(CONVERSATION, "later", ENVIRONMENT);
  outbox.interrupt(CONVERSATION, "run", ENVIRONMENT);
  await settle();

  assert.equal(held.calls.length, 0);
});
