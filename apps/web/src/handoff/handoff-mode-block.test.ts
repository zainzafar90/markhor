import assert from "node:assert/strict";
import { test } from "node:test";

import { modeBlockReason } from "./handoff-mode-block.ts";

test("pi cannot take a chat in Ask, and says why", () => {
  assert.equal(
    modeBlockReason("pi", { mode: "ask", plan: "off" }),
    "Only has Full access; this chat is in Ask",
  );
});

test("pi can take a chat already in Full access", () => {
  assert.equal(modeBlockReason("pi", { mode: "full_access", plan: "off" }), null);
});

test("agents with every mode never block", () => {
  assert.equal(modeBlockReason("codex", { mode: "ask", plan: "off" }), null);
});

test("an agent without plan mode needs Ask when plan is on", () => {
  assert.notEqual(modeBlockReason("pi", { mode: "full_access", plan: "on" }), null);
  assert.equal(modeBlockReason("codex", { mode: "full_access", plan: "on" }), null);
});

test("an unloaded mode blocks nothing", () => {
  assert.equal(modeBlockReason("pi", { mode: "", plan: "off" }), null);
});
