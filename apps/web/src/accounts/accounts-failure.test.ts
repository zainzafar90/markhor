import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import { accountFailure } from "./accounts-failure.ts";

type Failed = Exclude<ApiResult<unknown>, { kind: "ok" }>;

function inUse(message: string): Failed {
  return {
    kind: "rejected",
    status: 409,
    error: { environment_id: "e", error: "account_in_use", message },
    retryAfterMs: null,
  };
}

test("a refusal shows the server's own sentence, so the chat count is not lost", () => {
  const result = inUse("4 chats use Work; archive them first");

  assert.equal(accountFailure(result), "4 chats use Work; archive them first");
});

test("an unknown outcome is described, never shown as a refusal", () => {
  const text = accountFailure({ kind: "unknown", reason: "request timed out" });

  assert.match(text, /^No reply from this server\./);
  assert.match(text, /may have gone through/);
  assert.doesNotMatch(text, /request timed out/);
});
