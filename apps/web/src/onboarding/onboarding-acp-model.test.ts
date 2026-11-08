import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import type { AntigravityView } from "../contract/agent/antigravity-contract.ts";
import { acpEntries, antigravityLamp, plainAcp } from "./onboarding-acp-model.ts";
import { agentsLine, foundCount, type Machine } from "./onboarding-agents-model.ts";

function view(harness: AgentCliView["harness"], installed = true): AgentCliView {
  return { harness, binary_path: installed ? "/bin/x" : null } as AgentCliView;
}

function machine(harnesses: AgentCliView["harness"][], acp: Machine["acp"]): Machine {
  const agents = harnesses.map((harness) => view(harness));

  return {
    key: "m",
    label: "MacBook-Pro-ZZ",
    scan: { kind: "found", agents, rescanning: false },
    acp,
  };
}

const ACP = [
  { id: "hermes", label: "Hermes" },
  { id: "grok", label: "Grok" },
  { id: "devin", label: "Devin" },
];

function antigravity(status: AntigravityView["status"]): AntigravityView {
  return { status, version: null, loaded: false, problem: null, authorization_url: null };
}

test("ACP agents the server lists become configured entries, with a dark lamp", () => {
  const entries = acpEntries(ACP, undefined);

  assert.deepEqual(
    entries.map((entry) => [entry.id, entry.lamp]),
    [
      ["hermes", "idle"],
      ["grok", "idle"],
      ["devin", "idle"],
    ],
  );
});

test("Antigravity joins once, with its own state, and is not a plain row", () => {
  const listed = [...ACP, { id: "antigravity", label: "Antigravity" }];
  const entries = acpEntries(listed, antigravity("signed_out"));

  assert.equal(entries.filter((entry) => entry.id === "antigravity").length, 1);
  assert.equal(entries.at(-1)?.lamp, "signed-out");
  assert.deepEqual(
    plainAcp(entries).map((entry) => entry.id),
    ["hermes", "grok", "devin"],
  );
});

test("Antigravity maps to the dock lamp by its status", () => {
  assert.equal(antigravityLamp(antigravity("ready")), "ready");
  assert.equal(antigravityLamp(antigravity("signing_in")), "signed-out");
  assert.equal(antigravityLamp(antigravity("not_installed")), "off");
  assert.equal(antigravityLamp(antigravity("unsupported")), "off");
});

test("a few agents are named in the lead", () => {
  const few = machine(["claude"], acpEntries([ACP[0] ?? { id: "x", label: "x" }], undefined));

  assert.equal(
    agentsLine(few),
    "Found Claude Code and Hermes on MacBook-Pro-ZZ. Sign in to any you want to use.",
  );
});

test("many agents, ACP included, are counted instead of named", () => {
  const many = machine(
    ["claude", "codex", "opencode", "pi", "cursor"],
    acpEntries(ACP, antigravity("ready")),
  );

  assert.equal(foundCount(many), 9);
  assert.equal(agentsLine(many), "Found 9 agents on MacBook-Pro-ZZ.");
});

test("an antigravity that is not installed is not counted as found", () => {
  const some = machine(["claude"], acpEntries([], antigravity("not_installed")));

  assert.equal(foundCount(some), 1);
});
