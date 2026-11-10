import assert from "node:assert/strict";
import { test } from "node:test";

import type { CommandStatus } from "../contract/run/command-contract.ts";
import {
  acpAgentOf,
  chooseSend,
  defaultMode,
  steerGate,
  type SteerGateInput,
} from "./steer-gate.ts";

function input(patch: Partial<SteerGateInput> = {}): SteerGateInput {
  return {
    turn: { runId: "r1", status: "running", text: "build it" },
    harness: "claude",
    steerHarnesses: ["claude", "codex"],
    stopping: false,
    offline: false,
    staged: 0,
    text: "use staging",
    ...patch,
  };
}

test("a running turn on a steering agent with text is ready to steer that run", () => {
  assert.deepEqual(steerGate(input()), { kind: "ready", runId: "r1" });
});

test("no button unless the turn is running: queued, starting, unknown or idle", () => {
  const statuses: CommandStatus[] = ["queued", "dispatching", "dispatch_unknown", "completed"];

  for (const status of statuses) {
    const gate = steerGate(input({ turn: { runId: "r1", status, text: "x" } }));

    assert.equal(gate.kind, "hidden", status);
  }

  assert.equal(steerGate(input({ turn: null })).kind, "hidden");
});

test("after stop no steer is offered for that run", () => {
  assert.equal(steerGate(input({ stopping: true })).kind, "hidden");
});

test("an agent that cannot steer shows no button but says why", () => {
  const gate = steerGate(input({ harness: "opencode" }));

  assert.equal(gate.kind, "hidden");
  assert.match(gate.kind === "hidden" ? (gate.reason ?? "") : "", /cannot steer mid-turn/);
});

test("staged attachments, offline, compact and empty text turn steer off with a reason", () => {
  const cases: Array<[Partial<SteerGateInput>, RegExp]> = [
    [{ staged: 1 }, /text only/],
    [{ offline: true }, /offline/i],
    [{ text: "/compact" }, /own turn/],
    [{ turn: { runId: "r1", status: "running", text: "/compact" } }, /compacting/i],
    [{ text: "   " }, /type/i],
  ];

  for (const [patch, reason] of cases) {
    const gate = steerGate(input(patch));

    assert.equal(gate.kind, "off");
    assert.match(gate.kind === "off" ? gate.reason : "", reason);
  }
});

test("enter queues by default and the modifier steers, the setting flips both", () => {
  const ready = steerGate(input());

  assert.deepEqual(chooseSend(ready, "queue", false), { kind: "queue" });
  assert.deepEqual(chooseSend(ready, "queue", true), { kind: "steer", runId: "r1" });
  assert.deepEqual(chooseSend(ready, "steer", false), { kind: "steer", runId: "r1" });
  assert.deepEqual(chooseSend(ready, "steer", true), { kind: "queue" });
});

test("a wanted steer that is off is blocked, never quietly queued", () => {
  const off = steerGate(input({ staged: 2 }));
  const choice = chooseSend(off, "steer", false);

  assert.equal(choice.kind, "blocked");
});

test("without a steerable run the steer setting sends a normal message", () => {
  assert.deepEqual(chooseSend(steerGate(input({ turn: null })), "steer", false), {
    kind: "queue",
  });
});

test("a pending approval or question makes Send steer, whatever the setting", () => {
  const ready = steerGate(input());

  assert.equal(defaultMode("queue", true), "steer");
  assert.equal(defaultMode("queue", false), "queue");
  assert.deepEqual(chooseSend(ready, defaultMode("queue", true), false), {
    kind: "steer",
    runId: "r1",
  });
  assert.deepEqual(chooseSend(ready, defaultMode("queue", true), true), { kind: "queue" });
});

const agent = (steer: boolean) => ({
  id: "hermes",
  label: "Hermes",
  capabilities: { steer, fork: false, model_in_place: false },
});

const acp = (patch: Partial<SteerGateInput>) =>
  steerGate(input({ harness: "acp", steerHarnesses: ["acp"], ...patch }));

test("an ACP agent's own steer flag beats the harness list", () => {
  assert.equal(acp({ acpAgent: agent(false) }).kind, "hidden");
  assert.equal(acp({ acpAgent: agent(true) }).kind, "ready");
  assert.equal(acp({ acpAgent: { id: "hermes", label: "Hermes" } }).kind, "ready");
  assert.equal(acpAgentOf("hermes", [agent(true)])?.id, "hermes");
  assert.equal(acpAgentOf("gone", [agent(true)]), undefined);
});
