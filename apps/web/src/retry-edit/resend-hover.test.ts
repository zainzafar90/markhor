import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { preview } from "./resend-run-rig.ts";
import { resendGate } from "./resend-route.ts";

const prompt: Extract<Block, { kind: "user_text" }> = {
  block_id: "b",
  command_id: "c",
  ordinal: 1,
  run_id: "r",
  kind: "user_text",
  status: "completed",
  text: "hello",
  recovery: null,
};

test("a hover preview exposes the agent's reason before a retry click", () => {
  const shown = preview({ chat: { state: "unavailable", reason: "This agent can't go back yet" } });

  assert.deepEqual(resendGate(prompt, "retry", shown), {
    kind: "off",
    reason: "This agent can't go back yet",
  });
  assert.deepEqual(resendGate(prompt, "edit", shown), {
    kind: "off",
    reason: "This agent can't go back yet",
  });
});

test("unknown or available hover previews keep retry enabled", () => {
  assert.deepEqual(resendGate(prompt, "retry", undefined), { kind: "on" });
  assert.deepEqual(resendGate(prompt, "retry", preview()), { kind: "on" });
});
