import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliView } from "../../../contract/agent/agent-cli-contract.ts";
import type { AcpEntry } from "../../onboarding-acp-model.ts";
import type { Machine } from "../../onboarding-agents-model.ts";
import { dockEntries, lampLook, lampOf, seated } from "./dock-lamp.ts";

function view(harness: AgentCliView["harness"], status: AgentCliView["status"], enabled = true) {
  return { harness, status, enabled } as AgentCliView;
}

function found(agents: AgentCliView[], acp: AcpEntry[] = []): Machine {
  return { key: "m", label: "M", scan: { kind: "found", agents, rescanning: false }, acp };
}

function lamps(machines: Machine[]): string[] {
  return dockEntries(machines).map((entry) => `${entry.key}:${entry.lamp}`);
}

const WAITING = ["claude:off", "codex:off", "opencode:off", "pi:off"];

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

test("a configured ACP agent is seated but its lamp stays dark", () => {
  assert.equal(seated("idle"), true);
  assert.equal(lampLook("idle"), "off");
});

test("a scan that has not answered shows the four default keys, all dark", () => {
  const waiting: Machine = {
    key: "m",
    label: "M",
    scan: { kind: "checking", slow: false },
    acp: [{ id: "grok", label: "Grok", lamp: "idle" }],
  };

  assert.deepEqual(lamps([waiting]), WAITING);
  assert.deepEqual(lamps([]), WAITING);
});

test("the dock lists built-in then ACP agents, taking the best machine", () => {
  const first = found(
    [view("claude", "ready"), view("codex", "signed_out")],
    [{ id: "grok", label: "Grok", lamp: "idle" }],
  );
  const second = found(
    [view("codex", "ready"), view("opencode", "too_old")],
    [
      { id: "grok", label: "Grok", lamp: "ready" },
      { id: "antigravity", label: "Antigravity", lamp: "off" },
    ],
  );

  assert.deepEqual(lamps([first, second]), [
    "claude:ready",
    "codex:ready",
    "opencode:update",
    "acp:grok:ready",
    "acp:antigravity:off",
  ]);
});

test("the generic acp and fake harnesses never get a key of their own", () => {
  const all = found([view("acp", "ready"), view("fake", "ready"), view("pi", "ready")]);

  assert.deepEqual(lamps([all]), ["pi:ready"]);
});
