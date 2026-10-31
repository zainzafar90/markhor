import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatGroupTarget } from "./chat-group-target.ts";
import { partnerTarget } from "./chat-group-target.ts";
import { OFF, planReducer, type ChatGroupPlan } from "./chat-group-targets.ts";

const CODEX: ChatGroupTarget = { harness: "codex", model: null, effort: null };
const OPUS: ChatGroupTarget = { harness: "claude", model: "opus", effort: null };

function othersOf(plan: ChatGroupPlan): ChatGroupTarget[] {
  return plan.on ? plan.others : [];
}

test("starting compare adds one extra target, so the open chat has a partner", () => {
  const plan = planReducer(OFF, { kind: "start", target: CODEX });

  assert.deepEqual(othersOf(plan), [CODEX]);
});

test("a shift-click while compare is off turns it on with that model", () => {
  const plan = planReducer(OFF, { kind: "add", target: OPUS });

  assert.deepEqual(othersOf(plan), [OPUS]);
});

test("starting twice does not add a second extra target", () => {
  const once = planReducer(OFF, { kind: "start", target: CODEX });
  const twice = planReducer(once, { kind: "start", target: CODEX });

  assert.deepEqual(othersOf(twice), [CODEX]);
});

test("a fourth extra target is refused, since a group holds at most four with the open chat", () => {
  let plan: ChatGroupPlan = OFF;

  for (let count = 0; count < 5; count += 1) {
    plan = planReducer(plan, { kind: "add", target: OPUS });
  }

  assert.equal(othersOf(plan).length, 3);
});

test("a change edits one target and leaves the others", () => {
  let plan = planReducer(OFF, { kind: "add", target: CODEX });

  plan = planReducer(plan, { kind: "add", target: OPUS });
  plan = planReducer(plan, { kind: "change", index: 1, patch: { model: "sonnet" } });

  assert.deepEqual(othersOf(plan), [CODEX, { ...OPUS, model: "sonnet" }]);
});

test("removing the last extra target leaves compare, so one chat is never a group", () => {
  const plan = planReducer(planReducer(OFF, { kind: "add", target: CODEX }), {
    kind: "remove",
    index: 0,
  });

  assert.equal(plan.on, false);
});

test("stop returns to a single model", () => {
  const plan = planReducer(planReducer(OFF, { kind: "add", target: CODEX }), { kind: "stop" });

  assert.equal(plan.on, false);
});

test("the partner is another enabled agent, so a compare starts across agents", () => {
  assert.equal(partnerTarget("claude", ["claude", "codex", "pi"]).harness, "codex");
});

test("with one agent enabled the partner is the same agent, so the same model can run twice", () => {
  assert.equal(partnerTarget("claude", ["claude"]).harness, "claude");
});
