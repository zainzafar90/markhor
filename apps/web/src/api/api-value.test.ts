import assert from "node:assert/strict";
import { test } from "node:test";

import type { ErrorReply } from "../contract/conversation/reply-contract.ts";
import { apiValue } from "./api-value.ts";

const NOT_FOUND: ErrorReply = {
  environment_id: "e",
  error: "not_found",
  message: "gone",
};

test("an ok result gives its value", async () => {
  const value = await apiValue(
    { reportUnauthorized: () => {} },
    Promise.resolve({
      kind: "ok",
      status: 200,
      value: 7,
    }),
  );

  assert.equal(value, 7);
});

test("a rejection throws its message and does not end the session", async () => {
  let ended = 0;
  const call = apiValue(
    { reportUnauthorized: () => (ended += 1) },
    Promise.resolve({ kind: "rejected", status: 404, error: NOT_FOUND, retryAfterMs: null }),
  );

  await assert.rejects(call, /Not found on this server/);
  assert.equal(ended, 0);
});

test("a 401 ends the session once", async () => {
  let ended = 0;
  const call = apiValue(
    { reportUnauthorized: () => (ended += 1) },
    Promise.resolve({
      kind: "rejected",
      status: 401,
      error: { ...NOT_FOUND, error: "unauthorized" },
      retryAfterMs: null,
    }),
  );

  await assert.rejects(call);
  assert.equal(ended, 1);
});

test("a transport failure throws plain words, not its reason", async () => {
  const call = apiValue(
    { reportUnauthorized: () => {} },
    Promise.resolve({ kind: "unknown", reason: "offline" }),
  );

  await assert.rejects(call, /No reply from this server.*may have gone through/);
});
