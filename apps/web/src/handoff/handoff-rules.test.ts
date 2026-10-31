import assert from "node:assert/strict";
import { test } from "node:test";

import type { PendingSwitch } from "../contract/transfer/handoff-contract.ts";
import type { HandoffPreview } from "../contract/transfer/handoff-preview-contract.ts";
import { chipRefusal, chipView, type ChipPreview } from "./handoff-chip-view.ts";
import { WAIT_FOR_TURN, switchBlockedReason } from "./handoff-pick-reason.ts";
import { switchItems, type AgentChoice, type PickTarget } from "./handoff-picker-items.ts";

const ENV = "01920000-0000-7000-8000-00000000e001";

const PENDING: PendingSwitch = {
  from: { harness: "claude", model: "opus" },
  from_controls: { permission_mode: "auto", plan: "on", effort: "high" },
  kind: "switched",
  resumes: false,
};

const CODEX = { harness: "codex", model: "gpt-5.5" } as const;

function preview(over: Partial<HandoffPreview>): ChipPreview {
  const ready: HandoffPreview = {
    environment_id: ENV,
    pending: PENDING,
    brief: null,
    refusal: null,
    ...over,
  };

  return { kind: "ready", preview: ready };
}

const BRIEF = { text: "User:\nhi", tokens: 11_200, budget_tokens: 16_000, omitted_turns: 0 };

const AGENTS: AgentChoice[] = [
  { harness: "claude", label: "Claude", models: [] },
  { harness: "codex", label: "Codex", models: [{ id: "gpt-5.5", label: "GPT-5.5" }] },
];

function rows(over: Partial<Parameters<typeof switchItems>[0]> = {}) {
  const picked: PickTarget[] = [];
  const items = switchItems({
    current: { harness: "claude", model: "opus" },
    pendingFrom: null,
    agents: AGENTS,
    reason: null,
    modeBlock: () => null,
    pick: (target) => picked.push(target),
    ...over,
  });

  return { items, picked };
}

test("the chip names the target and the brief size when a brief will go", () => {
  const view = chipView({
    target: CODEX,
    pending: PENDING,
    preview: preview({ brief: BRIEF }),
    acpAgents: [],
  });

  assert.deepEqual(view, {
    kind: "brief",
    label: "Switching to Codex · brief 11.2k tokens",
    text: BRIEF.text,
    omitted: 0,
  });
});

test("the chip says no brief is needed when there is nothing to hand over", () => {
  const view = chipView({ target: CODEX, pending: PENDING, preview: preview({}), acpAgents: [] });

  assert.deepEqual(view, { kind: "empty", label: "Switching to Codex · no brief needed" });
});

test("a refusal shows its reason and blocks Send, so the text stays in the composer", () => {
  const view = chipView({
    target: CODEX,
    pending: PENDING,
    preview: preview({ refusal: "This chat's last message is too long to hand over" }),
    acpAgents: [],
  });

  assert.equal(view.kind, "refused");
  assert.equal(chipRefusal(view), "This chat's last message is too long to hand over");
  assert.equal(chipRefusal({ kind: "empty", label: "x" }), null);
  assert.equal(chipRefusal(null), null);
});

test("going back to an agent that resumes its session says so", () => {
  const view = chipView({
    target: { harness: "claude", model: "opus" },
    pending: { ...PENDING, resumes: true },
    preview: preview({ pending: { ...PENDING, resumes: true } }),
    acpAgents: [],
  });

  assert.equal(view.label, "Switching back to Claude · no brief needed");
});

test("a fresh session on the same agent has its own wording", () => {
  const fresh = { ...PENDING, kind: "fresh" } as const;
  const view = chipView({
    target: { harness: "claude", model: "opus" },
    pending: fresh,
    preview: preview({ pending: fresh, brief: BRIEF }),
    acpAgents: [],
  });

  assert.equal(view.label, "Fresh session on Claude · brief 11.2k tokens");
});

test("a turn running blocks the pick with the reason the server also gives", () => {
  assert.equal(switchBlockedReason({ offline: null, busy: true }), WAIT_FOR_TURN);
  assert.equal(switchBlockedReason({ offline: null, busy: false }), null);
});

test("offline outranks a running turn, since nothing can be sent either way", () => {
  assert.equal(switchBlockedReason({ offline: "Not connected", busy: true }), "Not connected");
});

test("agent rows are disabled and carry the reason while a turn runs", () => {
  const { items, picked } = rows({ reason: WAIT_FOR_TURN });

  assert.ok(items.length > 0);
  assert.ok(items.every((item) => item.disabled === true && item.hint === WAIT_FOR_TURN));
  assert.deepEqual(picked, []);
});

test("the current agent is checked and offers a fresh session", () => {
  const { items, picked } = rows();
  const current = items.find((item) => item.id === "agent:claude");
  const fresh = items.find((item) => item.id === "fresh");

  assert.equal(current?.checked, true);
  assert.equal(fresh?.label, "Same agent, fresh session");
  fresh?.run();
  assert.deepEqual(picked, [{ harness: "claude", model: "opus", fresh: true }]);
});

test("another agent is picked by its default model, or by a listed model", () => {
  const { items, picked } = rows();

  items.find((item) => item.id === "agent:codex")?.run();
  items.find((item) => item.id === "agent:codex:gpt-5.5")?.run();
  assert.deepEqual(picked, [
    { harness: "codex", fresh: false },
    { harness: "codex", model: "gpt-5.5", fresh: false },
  ]);
});

test("picking the original agent back is offered as an undo with its old model", () => {
  const { items, picked } = rows({
    current: CODEX,
    pendingFrom: { harness: "claude", model: "opus" },
  });
  const undo = items.find((item) => item.id === "agent:claude");

  assert.equal(undo?.hint, "Undo the switch");
  undo?.run();
  assert.deepEqual(picked, [{ harness: "claude", model: "opus", fresh: false }]);
});

test("an ACP agent is picked with its id", () => {
  const { items, picked } = rows({
    agents: [{ harness: "acp", acp_agent: "hermes", label: "Hermes", models: [] }],
  });

  items.find((item) => item.id === "agent:acp:hermes")?.run();
  assert.deepEqual(picked, [{ harness: "acp", acp_agent: "hermes", fresh: false }]);
});
