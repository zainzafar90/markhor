import assert from "node:assert/strict";
import { test } from "node:test";

import { agentGroups, agentTabs } from "./handoff-agent-tabs.ts";
import type { AgentChoice, PickTarget } from "./handoff-picker-items.ts";

const claude: AgentChoice = {
  harness: "claude",
  label: "Claude Code",
  models: [{ id: "opus", label: "Opus" }],
};
const codex: AgentChoice = {
  harness: "codex",
  label: "Codex",
  models: [{ id: "gpt", label: "GPT" }],
};

function tabs(reason: string | null, pick: (target: PickTarget) => void = () => undefined) {
  return agentTabs({
    current: { harness: "claude", model: "opus" },
    pendingFrom: null,
    agents: [claude, codex],
    reason,
    modeBlock: () => null,
    pick,
  });
}

test("the current agent has a fresh row and no model rows", () => {
  const [current] = tabs(null);

  assert.equal(current?.current, true);
  assert.deepEqual(current?.rows, []);
  assert.equal(current?.fresh?.id, "fresh");
});

test("another agent lists its default, then models without the agent's name", () => {
  const other = tabs(null)[1];

  assert.deepEqual(
    other?.rows.map((row) => row.label),
    ["Default", "GPT"],
  );
});

test("picking another agent's model moves the chat to that model", () => {
  const picks: PickTarget[] = [];

  tabs(null, (target) => picks.push(target))[1]?.rows[1]?.run();

  assert.deepEqual(picks, [{ harness: "codex", model: "gpt", fresh: false }]);
});

test("a blocked switch disables the rows and hides fresh", () => {
  const [current, other] = tabs("Stop the run first");

  assert.equal(current?.fresh, null);
  assert.equal(other?.rows[0]?.disabled, true);
  assert.equal(other?.rows[0]?.hint, "Stop the run first");
});

test("accounts of one agent share a group", () => {
  const work: AgentChoice = { ...claude, account: "work", label: "Claude Code · Work" };
  const groups = agentGroups(
    agentTabs({
      current: { harness: "claude", model: "opus" },
      pendingFrom: null,
      agents: [claude, work, codex],
      reason: null,
      modeBlock: () => null,
      pick: () => undefined,
    }),
  );

  assert.deepEqual(
    groups.map((group) => [group.label, group.current, group.tabs.length]),
    [
      ["Claude Code", true, 2],
      ["Codex", false, 1],
    ],
  );
});

test("the undo row says so, and Default stays a real default", () => {
  const picks: PickTarget[] = [];
  const [undo, fallback] =
    agentTabs({
      current: { harness: "codex", model: "gpt" },
      pendingFrom: { harness: "claude", model: "opus" },
      agents: [claude, codex],
      reason: null,
      modeBlock: () => null,
      pick: (target) => picks.push(target),
    })[0]?.rows ?? [];

  assert.equal(undo?.label, "Undo the switch");
  assert.equal(undo?.hint, undefined);
  assert.equal(fallback?.label, "Default");
  undo?.run();
  fallback?.run();
  assert.deepEqual(picks, [
    { harness: "claude", model: "opus", fresh: false },
    { harness: "claude", fresh: false },
  ]);
});
