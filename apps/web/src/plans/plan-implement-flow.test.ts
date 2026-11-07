import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatSendResult } from "../composer/composer-send.ts";
import { createImplementFlow } from "./plan-implement-flow.ts";

function counted(result: ChatSendResult) {
  const calls = { count: 0 };
  const flow = createImplementFlow(() => {
    calls.count += 1;

    return result;
  });

  return { flow, calls };
}

test("nothing is sent before start or while plan off is saving", () => {
  const { flow, calls } = counted({ kind: "sent" });

  flow.settle("send", null);
  flow.start();
  flow.settle("wait", null);

  assert.equal(calls.count, 0);
  assert.equal(flow.snapshot().waiting, true);
});

test("a saved plan off sends exactly once", () => {
  const { flow, calls } = counted({ kind: "sent" });

  flow.start();
  flow.settle("send", null);
  flow.settle("send", null);

  assert.equal(calls.count, 1);
  assert.deepEqual(flow.snapshot(), { waiting: false, error: null });
});

test("a failed plan off never sends and shows why", () => {
  const { flow, calls } = counted({ kind: "sent" });

  flow.start();
  flow.settle("failed", "Plan mode not changed");

  assert.equal(calls.count, 0);
  assert.deepEqual(flow.snapshot(), { waiting: false, error: "Plan mode not changed" });
});

test("a failed send shows its message", () => {
  const { flow } = counted({ kind: "failed", message: "Not sent: still connecting." });

  flow.start();
  flow.settle("send", null);

  assert.equal(flow.snapshot().error, "Not sent: still connecting.");
});
