import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { isSendNowKey, NOTHING_RUNNING, sendNowState, type SendNowKey } from "./queued-send-now.ts";
import { CANNOT_STEER, steerGate, type SteerGateInput } from "./steer-gate.ts";

const MAC = defaultBindings("mac");
const OTHER = defaultBindings("other");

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
  assert.equal(isSendNowKey(press({ meta: true }), MAC), true);
  assert.equal(isSendNowKey(press({ ctrl: true }), OTHER), true);
});

test("ctrl enter on a mac is the second send now key", () => {
  assert.equal(isSendNowKey(press({ ctrl: true }), MAC), true);
});

test("a rebound flip key sends the queued row now and the old key does not", () => {
  const moved = rebound("mac", "composer.flip", "Mod+Shift+Enter");

  assert.equal(isSendNowKey(press({ meta: true, shift: true }), moved), true);
  assert.equal(isSendNowKey(press({ meta: true }), moved), false);
});

test("plain enter, shift, alt and ime composition never send it now", () => {
  assert.equal(isSendNowKey(press({}), MAC), false);
  assert.equal(isSendNowKey(press({ meta: true, shift: true }), MAC), false);
  assert.equal(isSendNowKey(press({ ctrl: true, alt: true }), OTHER), false);
  assert.equal(isSendNowKey(press({ meta: true, composing: true }), MAC), false);
  assert.equal(isSendNowKey(press({ key: "s", meta: true }), MAC), false);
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

test("an ACP agent that cannot steer keeps send now off", () => {
  const agent = {
    id: "h",
    label: "H",
    capabilities: { steer: false, fork: false, model_in_place: false },
  };
  const state = sendNowState(gate({ harness: "acp", steerHarnesses: ["acp"], acpAgent: agent }));

  assert.notEqual(state.kind, "ready");
});
