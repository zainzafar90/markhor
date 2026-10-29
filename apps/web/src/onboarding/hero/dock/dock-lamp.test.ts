import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliView } from "../../../contract/agent-cli-contract.ts";
import type { Machine } from "../../onboarding-agents-model.ts";
import { dockLamps, lampLook, lampOf, seated } from "./dock-lamp.ts";

function view(harness: AgentCliView["harness"], status: AgentCliView["status"], enabled = true) {
  return { harness, status, enabled } as AgentCliView;
}

function found(...agents: AgentCliView[]): Machine {
  return { key: "m", label: "M", scan: { kind: "found", agents, rescanning: false } };
}

test("only a ready, enabled agent lights green", () => {
  assert.equal(lampOf(view("claude", "ready")), "ready");
  assert.equal(lampOf(view("claude", "ready", false)), "update");
});

test("signed out and too old are both amber, but differ in state", () => {
  assert.equal(lampOf(view("codex", "signed_out")), "signed-out");
  assert.equal(lampOf(view("codex", "too_old")), "update");
  assert.equal(lampLook("signed-out"), "amber");
  assert.equal(lampLook("update"), "amber");
});

test("not installed, unknown and missing stay dark with an empty socket", () => {
  for (const state of [
    lampOf(view("pi", "not_installed")),
    lampOf(view("pi", "unknown")),
    lampOf(undefined),
  ]) {
    assert.equal(state, "off");
    assert.equal(seated(state), false);
  }
});

test("a scan that has not answered invents nothing", () => {
  const waiting: Machine = { key: "m", label: "M", scan: { kind: "checking", slow: false } };

  assert.deepEqual(dockLamps([waiting]), ["off", "off", "off", "off"]);
  assert.deepEqual(dockLamps([]), ["off", "off", "off", "off"]);
});

test("the dock follows claude, codex, opencode, pi, taking the best machine", () => {
  const first = found(view("claude", "ready"), view("codex", "signed_out"));
  const second = found(view("codex", "ready"), view("opencode", "too_old"));

  assert.deepEqual(dockLamps([first, second]), ["ready", "ready", "update", "off"]);
});
