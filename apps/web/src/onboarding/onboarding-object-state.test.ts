import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliView } from "../contract/agent-cli-contract.ts";
import type { MachineScan } from "./onboarding-agents-model.ts";
import { dockSockets, firstSeated, machineForm, machineLook } from "./onboarding-object-state.ts";
import type { MachineInfo } from "./onboarding-machines-model.ts";

function info(patch: Partial<MachineInfo>): MachineInfo {
  return { key: "a", label: "A", current: false, status: "online", ...patch };
}

function agent(patch: Partial<AgentCliView>): AgentCliView {
  return {
    harness: "claude",
    status: "ready",
    enabled: true,
    binary_path: "/usr/bin/claude",
    off_path_at: null,
    version: "1.0.0",
    minimum_version: "1.0.0",
    sign_in: "signed_in",
    account: null,
    providers: [],
    fix: null,
    update_command: "",
    login_command: "",
    install_command: null,
    checked_at: "2026-10-29T00:00:00Z",
    update: null,
    ...patch,
  };
}

function found(agents: AgentCliView[]): MachineScan {
  return { kind: "found", agents, rescanning: false };
}

test("an online machine is awake, a connecting one is asked, any other is dark", () => {
  assert.equal(machineLook(info({ status: "online" })), "awake");
  assert.equal(machineLook(info({ status: "connecting" })), "checking");
  assert.equal(machineLook(info({ status: "offline" })), "dark");
  assert.equal(machineLook(info({ status: "unauthorized" })), "dark");
});

test("this machine is the laptop and peers take turns as rack and mini PC", () => {
  assert.equal(machineForm(info({ current: true }), 0), "laptop");
  assert.equal(machineForm(info({}), 0), "rack");
  assert.equal(machineForm(info({}), 1), "minipc");
});

test("a socket stays empty until the check has found its agent", () => {
  for (const scan of [
    { kind: "checking", slow: false },
    { kind: "asleep" },
    { kind: "unreachable", message: "no" },
  ] satisfies MachineScan[]) {
    assert.ok(dockSockets(scan).every((socket) => socket.seat === "empty"));
  }
});

test("a found agent seats, and its light is on only when it is signed in", () => {
  const sockets = dockSockets(
    found([
      agent({ harness: "claude", sign_in: "signed_in" }),
      agent({ harness: "codex", status: "signed_out", sign_in: "signed_out" }),
    ]),
  );

  assert.deepEqual(sockets.slice(0, 2), [
    { agent: "claude", seat: "seated", lit: true },
    { agent: "codex", seat: "seated", lit: false },
  ]);
});

test("a missing agent leaves its socket empty", () => {
  const sockets = dockSockets(
    found([agent({ harness: "pi", status: "not_installed", binary_path: null })]),
  );

  assert.equal(sockets.find((socket) => socket.agent === "pi")?.seat, "empty");
  assert.equal(sockets.find((socket) => socket.agent === "opencode")?.seat, "empty");
});

test("there is one socket for each known agent, in dock order", () => {
  assert.deepEqual(
    dockSockets({ kind: "asleep" }).map((socket) => socket.agent),
    ["claude", "codex", "opencode", "pi"],
  );
});

test("the first seated agent names the card's mark, none when nothing seated", () => {
  const seated = dockSockets(found([agent({ harness: "codex" })]));

  assert.equal(firstSeated(seated), "codex");
  assert.equal(firstSeated(dockSockets({ kind: "asleep" })), null);
});
