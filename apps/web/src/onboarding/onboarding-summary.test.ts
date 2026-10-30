import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliView } from "../contract/agent-cli-contract.ts";
import type { Machine } from "./onboarding-agents-model.ts";
import { planOf, statusText, type MachineInfo } from "./onboarding-machines-model.ts";
import {
  agentsSummary,
  lookSummary,
  machinesSummary,
  projectSummary,
  type ThemeFacts,
} from "./onboarding-summary.ts";

function info(patch: Partial<MachineInfo> = {}): MachineInfo {
  return { key: "vps", label: "VPS", current: true, status: "online", ...patch };
}

function agent(harness: AgentCliView["harness"], ready: boolean): AgentCliView {
  return {
    harness,
    status: ready ? "ready" : "signed_out",
    enabled: true,
    binary_path: `/bin/${harness}`,
    off_path_at: null,
    version: "1.0.0",
    minimum_version: "1.0.0",
    sign_in: ready ? "signed_in" : "signed_out",
    account: null,
    providers: [],
    fix: null,
    update_command: "u",
    login_command: "l",
    install_command: null,
    checked_at: "2026-10-26T09:00:00.000Z",
    update: null,
  };
}

function found(label: string, ...agents: AgentCliView[]): Machine {
  return { key: label, label, scan: { kind: "found", agents, rescanning: false }, acp: [] };
}

test("an online or connecting machine is scanned, so the agent list is there on arrival", () => {
  assert.equal(planOf(info()), "scan");
  assert.equal(planOf(info({ status: "connecting" })), "scan");
});

test("an offline hub peer is asleep and is not scanned", () => {
  assert.equal(planOf(info({ current: false, status: "offline" })), "asleep");
  assert.equal(statusText(info({ current: false, status: "offline" })), "Asleep");
});

test("this page's own server being offline is unreachable, never called asleep", () => {
  assert.equal(planOf(info({ status: "offline" })), "unreachable");
  assert.equal(statusText(info({ status: "offline" })), "Can't reach");
});

test("a server that refused the token is unreachable and asks for pairing again", () => {
  assert.equal(planOf(info({ status: "unauthorized" })), "unreachable");
  assert.equal(statusText(info({ status: "unauthorized" })), "Needs pairing again");
});

test("the machines line lists names and marks the asleep one", () => {
  const infos = [info(), info({ key: "mac", label: "Mac", current: false, status: "offline" })];

  assert.equal(machinesSummary(infos), "VPS, Mac (asleep)");
});

test("the machines line marks an unreachable server too, so Done never claims it is fine", () => {
  assert.equal(machinesSummary([info({ status: "offline" })]), "VPS (can't reach)");
});

test("the agents line is a count of what the machines found, ACP agents included", () => {
  const vps = found("VPS", agent("claude", true), agent("codex", true), agent("pi", false));
  const mac = {
    ...found("Mac", agent("claude", true)),
    acp: [{ id: "grok", label: "Grok", lamp: "idle" as const }],
  };

  assert.equal(agentsSummary([vps, mac]), "4 agents");
  assert.equal(agentsSummary([found("VPS", agent("claude", true))]), "1 agent");
});

test("the agents line says none yet instead of an empty string", () => {
  assert.equal(agentsSummary([found("VPS")]), "None yet");
});

test("the agents line says a machine is still being checked rather than reporting it empty", () => {
  const machines: Machine[] = [
    { key: "vps", label: "VPS", scan: { kind: "checking", slow: false }, acp: [] },
  ];

  assert.equal(agentsSummary(machines), "Still checking");
});

test("the look line names the mode, or the theme label", () => {
  const nord: ThemeFacts = { name: "nord", label: "Nord", scheme: "dark" };

  assert.equal(lookSummary({ kind: "system" }, []), "System");
  assert.equal(lookSummary({ kind: "light" }, []), "Light");
  assert.equal(lookSummary({ kind: "named", name: "nord" }, [nord]), "Nord");
});

test("a named theme that is no longer installed shows its saved name instead of throwing", () => {
  assert.equal(lookSummary({ kind: "named", name: "gone" }, []), "gone");
});

test("the project line is the first project's name, or None yet", () => {
  assert.equal(projectSummary(["markhor", "other"], true), "markhor");
  assert.equal(projectSummary([], true), "None yet");
});
