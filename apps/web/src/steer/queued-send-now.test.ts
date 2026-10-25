import assert from "node:assert/strict";
import { test } from "node:test";

import {
  isSendNowKey,
  NOTHING_RUNNING,
  sendNowHint,
  sendNowState,
  type SendNowKey,
} from "./queued-send-now.ts";
import { CANNOT_STEER, steerGate, type SteerGateInput } from "./steer-gate.ts";

const press = (patch: Partial<SendNowKey>): SendNowKey => ({
  key: "Enter",
  meta: false,
  ctrl: false,
  shift: false,
  alt: false,
  composing: false,
  ...patch,
});

function gate(patch: Partial<SteerGateInput> = {}) {
  return steerGate({
    turn: { runId: "r1", status: "running", text: "build" },
    harness: "claude",
    steerHarnesses: ["claude"],
    stopping: false,
    offline: false,
    staged: 0,
    text: "queued text",
    ...patch,
  });
}

test("cmd enter on mac and ctrl enter elsewhere send the queued row now", () => {
  assert.equal(isSendNowKey(press({ meta: true })), true);
  assert.equal(isSendNowKey(press({ ctrl: true })), true);
});

test("plain enter, shift, alt and ime composition never send it now", () => {
  assert.equal(isSendNowKey(press({})), false);
  assert.equal(isSendNowKey(press({ meta: true, shift: true })), false);
  assert.equal(isSendNowKey(press({ ctrl: true, alt: true })), false);
  assert.equal(isSendNowKey(press({ meta: true, composing: true })), false);
  assert.equal(isSendNowKey(press({ key: "s", meta: true })), false);
});

test("the hint reads as the platform writes it", () => {
  assert.equal(sendNowHint(true), "⌘↵");
  assert.equal(sendNowHint(false), "Ctrl+Enter");
});

test("a live run on a steering agent makes send now ready for that run", () => {
  assert.deepEqual(sendNowState(gate()), { kind: "ready", runId: "r1" });
});

test("every blocked case is off with its reason, never silently hidden", () => {
  const cases: Array<[Partial<SteerGateInput>, string]> = [
    [{ harness: "opencode" }, CANNOT_STEER],
    [{ turn: null }, NOTHING_RUNNING],
    [{ turn: { runId: "r1", status: "dispatching", text: "x" } }, NOTHING_RUNNING],
    [{ offline: true }, "Offline"],
    [{ stopping: true }, "Stopping"],
    [{ staged: 1 }, "text only"],
  ];

  for (const [patch, reason] of cases) {
    const state = sendNowState(gate(patch));

    assert.equal(state.kind, "off");
    assert.ok(state.kind === "off" && state.reason.includes(reason), JSON.stringify(state));
  }
});
