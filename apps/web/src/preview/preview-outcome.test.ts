import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { PreviewSlotReply } from "../contract/workspace/preview-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { addressText, openOutcome, serverText, stoppedText } from "./preview-outcome.ts";

const ENV = "01920000-0000-7000-8000-00000000e001";
const SLOT = {
  slot: 0,
  conversation_id: "01920000-0000-7000-8000-00000000c001",
  upstream_port: 5173,
  gateway_port: 41233,
  label: "web",
  state: "running" as const,
};

function rejected(error: ErrorCode, message: string): ApiResult<PreviewSlotReply> {
  return {
    kind: "rejected",
    status: 409,
    error: { environment_id: ENV, error, message },
    retryAfterMs: null,
  };
}

test("an opened slot is handed to the pane as it is", () => {
  const reply: PreviewSlotReply = { environment_id: ENV, replayed: false, slot: SLOT };

  assert.deepEqual(openOutcome({ kind: "ok", status: 201, value: reply }), {
    kind: "open",
    slot: SLOT,
  });
});

test("a server Markhor did not start asks for a confirmation instead of failing", () => {
  assert.deepEqual(openOutcome(rejected("confirm_required", "confirm")), { kind: "confirm" });
});

test("a public bind says the preview is off, not that something broke", () => {
  assert.deepEqual(openOutcome(rejected("preview_off", "off")), { kind: "off" });
});

test("every other refusal and an unknown outcome keep their message", () => {
  const full = openOutcome(rejected("preview_limit", "10 previews are open"));
  const lost = openOutcome({ kind: "unknown", reason: "network error" });

  assert.equal(full.kind, "failed");
  assert.ok(full.kind === "failed" && full.message.includes("10 previews are open"));
  assert.equal(lost.kind, "failed");
});

test("chips and the stopped line name the server and its port", () => {
  assert.equal(serverText({ label: "web", port: 5173 }), "web · 5173");
  assert.equal(stoppedText({ ...SLOT, state: "stopped" }), "web · 5173 stopped");
});

test("the address bar names what is open or opening, and nothing when idle", () => {
  assert.equal(addressText({ kind: "idle" }), "");
  assert.equal(addressText({ kind: "opening", port: 5173 }), "localhost:5173");
  assert.equal(addressText({ kind: "confirm", port: 8080, path: "/" }), "localhost:8080");
});
