import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliView } from "../contract/agent-cli-contract.ts";
import {
  agentRing,
  agentsLine,
  continueModel,
  rowOf,
  type Machine,
  type MachineScan,
} from "./onboarding-agents-model.ts";

function view(patch: Partial<AgentCliView> = {}): AgentCliView {
  return {
    harness: "claude",
    status: "ready",
    enabled: true,
    binary_path: "/bin/claude",
    off_path_at: null,
    version: "2.1.310",
    minimum_version: "2.1.0",
    sign_in: "signed_in",
    account: null,
    providers: [],
    fix: null,
    update_command: "claude update",
    login_command: "claude auth login",
    install_command: null,
    checked_at: "2026-10-26T09:00:00.000Z",
    update: null,
    ...patch,
  };
}

function machine(scan: MachineScan, label = "VPS"): Machine {
  return { key: label, label, scan, acp: [] };
}

function found(...agents: AgentCliView[]): MachineScan {
  return { kind: "found", agents, rescanning: false };
}

test("an agent that is installed, new enough and signed in reads Ready with no action", () => {
  assert.deepEqual(rowOf(view()), { status: "Ready", action: { kind: "none" } });
});

test("a signed-out agent is not ready and offers Sign in with its login command", () => {
  const row = rowOf(view({ status: "signed_out", sign_in: "signed_out" }));

  assert.equal(row.status, "Signed out");
  assert.deepEqual(row.action, { kind: "sign-in", command: "claude auth login" });
});

test("a too-old agent names both versions and offers Update", () => {
  const row = rowOf(view({ status: "too_old", version: "2.0.1", minimum_version: "2.1" }));

  assert.equal(row.status, "Too old (2.0.1, needs 2.1)");
  assert.deepEqual(row.action, { kind: "update" });
});

test("a missing agent offers its install command to copy, and Markhor never runs it", () => {
  const row = rowOf(
    view({
      status: "not_installed",
      binary_path: null,
      version: null,
      install_command: "npm i -g x",
    }),
  );

  assert.equal(row.status, "Not installed");
  assert.deepEqual(row.action, { kind: "install", command: "npm i -g x" });
});

test("a missing agent with no known install command offers nothing rather than an empty command", () => {
  const row = rowOf(view({ status: "not_installed", binary_path: null, install_command: null }));

  assert.deepEqual(row.action, { kind: "none" });
});

test("an agent whose state is unknown says so instead of passing as ready", () => {
  assert.deepEqual(rowOf(view({ status: "unknown" })), {
    status: "Unknown",
    action: { kind: "none" },
  });
});

test("continue is plain when at least one machine has one ready agent", () => {
  const machines = [machine(found(view({ status: "signed_out" }))), machine(found(view()), "Mac")];

  assert.deepEqual(continueModel(machines), { label: "Continue", reason: null });
});

test("with no ready agent continue stays on, renamed, and says why", () => {
  const machines = [machine(found(view({ status: "signed_out", sign_in: "signed_out" })))];

  assert.deepEqual(continueModel(machines), {
    label: "Continue without an agent",
    reason: "No agent is signed in yet; chats can't run until one is",
  });
});

test("while a scan is still running continue says it is still checking instead of claiming no agent", () => {
  const machines = [machine({ kind: "checking", slow: false })];

  assert.deepEqual(continueModel(machines), {
    label: "Continue",
    reason: "Still checking for agents; you can go on",
  });
});

test("an asleep machine does not stop continue from being plain when another has a ready agent", () => {
  const machines = [machine({ kind: "asleep" }, "Mac"), machine(found(view()))];

  assert.equal(continueModel(machines).reason, null);
});

test("the agents line lists installed agents and points at sign-in", () => {
  const scan = found(
    view(),
    view({ harness: "codex" }),
    view({ harness: "pi", status: "not_installed", binary_path: null }),
  );

  assert.equal(
    agentsLine(machine(scan)),
    "Found Claude Code and Codex on VPS. Sign in to any you want to use.",
  );
});

test("the agents line says it is looking while the scan runs, and still checking after five seconds", () => {
  assert.equal(
    agentsLine(machine({ kind: "checking", slow: false })),
    "Looking for agents on VPS…",
  );
  assert.equal(agentsLine(machine({ kind: "checking", slow: true })), "Still checking VPS…");
});

test("the agents line for a machine with no installed agent says none were found", () => {
  const scan = found(view({ status: "not_installed", binary_path: null }));

  assert.equal(agentsLine(machine(scan)), "No agents found on VPS.");
});

test("an agent found outside the server's PATH shows the PATH fix, not an install command", () => {
  const row = rowOf(
    view({
      status: "not_installed",
      off_path_at: "/home/me/.local/bin/claude",
      install_command: "npm i -g x",
      fix: "Add /home/me/.local/bin to PATH",
    }),
  );

  assert.deepEqual(row.action, { kind: "none" });
});

test("an agent the server has not enabled is not called Ready", () => {
  assert.equal(rowOf(view({ enabled: false })).status, "Ready, but not enabled on this server");
});

test("only a disabled agent that is installed still means no usable agent", () => {
  const model = continueModel([machine(found(view({ enabled: false })))]);

  assert.equal(model.label, "Continue without an agent");
});

test("the agents line names an unreachable or asleep machine without scanning it", () => {
  assert.equal(agentsLine(machine({ kind: "unreachable", message: "x" })), "Can't reach VPS.");
  assert.equal(
    agentsLine(machine({ kind: "asleep" }, "Mac")),
    "Mac is asleep. Wake it to check its agents.",
  );
});

test("a ready agent is a done ring, one that wants you is amber, a missing one is an empty ring", () => {
  assert.equal(agentRing(view()), "done");
  assert.equal(agentRing(view({ enabled: false })), "needs_you");
  assert.equal(agentRing(view({ status: "signed_out" })), "needs_you");
  assert.equal(agentRing(view({ status: "too_old" })), "needs_you");
  assert.equal(agentRing(view({ status: "not_installed", binary_path: null })), "queued");
  assert.equal(agentRing(view({ status: "unknown" })), "queued");
});
