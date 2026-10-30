import assert from "node:assert/strict";
import { test } from "node:test";

import type { ErrorCode } from "../contract/reply-contract.ts";
import { describeFailure } from "./markhor-api.ts";

function rejected(error: ErrorCode, message: string): Parameters<typeof describeFailure>[0] {
  return {
    kind: "rejected",
    status: 404,
    retryAfterMs: null,
    error: { environment_id: null, error, message },
  };
}

test("a rejection reads as a sentence with no code prefix", () => {
  const text = describeFailure(
    rejected("not_found", "that message is not a turn that can be rewound to"),
  );

  assert.equal(text, "That message is not a turn that can be rewound to.");
});

test("internal codes use a fixed sentence", () => {
  assert.equal(
    describeFailure(rejected("persistence_failed", "stored json is invalid: eof")),
    "The server couldn't save that. Try again.",
  );
});

test("an empty message falls back, never the raw code", () => {
  const text = describeFailure(rejected("git_failed", ""));

  assert.ok(!text.includes("git_failed"));
});
