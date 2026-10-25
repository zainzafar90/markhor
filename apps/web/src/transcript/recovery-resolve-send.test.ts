import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/zenro-api.ts";
import { resolveThenSend } from "./recovery-send-again.ts";

const OK: ApiResult<unknown> = { kind: "ok", status: 200, value: {} };

test("a refused resolve reports why and sends nothing", async () => {
  let sends = 0;
  const outcome = await resolveThenSend({
    resolve: () => Promise.resolve({ kind: "unknown", reason: "offline" }),
    sendAgain: () => {
      sends += 1;
      return { kind: "sent", commandId: "c" };
    },
  });

  assert.deepEqual(outcome, { kind: "failed", message: "offline" });
  assert.equal(sends, 0);
});

test("resolving without a resend never sends", async () => {
  const outcome = await resolveThenSend({ resolve: () => Promise.resolve(OK), sendAgain: null });

  assert.deepEqual(outcome, { kind: "done" });
});

test("a resend that cannot start says so instead of vanishing", async () => {
  const outcome = await resolveThenSend({
    resolve: () => Promise.resolve(OK),
    sendAgain: () => ({ kind: "failed", message: "Not connected yet. Try again in a moment." }),
  });

  assert.deepEqual(outcome, {
    kind: "failed",
    message: "Not connected yet. Try again in a moment.",
  });
});

test("a resolved message is sent again exactly once", async () => {
  let sends = 0;
  const outcome = await resolveThenSend({
    resolve: () => Promise.resolve(OK),
    sendAgain: () => {
      sends += 1;
      return { kind: "sent", commandId: "c" };
    },
  });

  assert.deepEqual(outcome, { kind: "done" });
  assert.equal(sends, 1);
});
