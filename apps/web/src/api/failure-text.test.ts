import assert from "node:assert/strict";
import { test } from "node:test";

import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { describeFailure } from "./markhor-api.ts";

function rejected(error: ErrorCode, message: string): Parameters<typeof describeFailure>[0] {
  return {
    kind: "rejected",
    status: 404,
    retryAfterMs: null,
    error: { environment_id: null, error, message },
  };
}

test("a rejection reads as plain words with no code prefix", () => {
  const text = describeFailure(
    rejected("invalid", "that message is not a turn that can be rewound to"),
  );

  assert.equal(text, "That wasn't accepted: that message is not a turn that can be rewound to.");
});

test("internal codes use a fixed sentence", () => {
  assert.equal(
    describeFailure(rejected("rate_limited", "bucket 7 empty")),
    "Too many requests at once. Wait a moment, then try again.",
  );
});

test("an unknown outcome keeps the server's retry guidance", () => {
  assert.equal(
    describeFailure(rejected("persistence_failed", "not confirmed; retry with the same id")),
    "Not confirmed; retry with the same id.",
  );
});

test("an empty message falls back, never the raw code", () => {
  const text = describeFailure(rejected("git_failed", ""));

  assert.ok(!text.includes("git_failed"));
});
