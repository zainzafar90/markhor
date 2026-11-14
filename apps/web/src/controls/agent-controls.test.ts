import assert from "node:assert/strict";
import { test } from "node:test";

import { composerMoreItems } from "../composer/composer-more-items.ts";
import {
  AGENT_SUPPORT,
  MODE_LABEL,
  MODE_SHORT,
  modeIcon,
  planToggleValue,
} from "./agent-controls.ts";

test("each permission mode has its icon", () => {
  assert.equal(modeIcon("ask"), "lock");
  assert.equal(modeIcon("auto_accept_edits"), "pen");
  assert.equal(modeIcon("auto"), "sparkles");
  assert.equal(modeIcon("full_access"), "shield-off");
});

test("mode names read as the plain short copy", () => {
  assert.deepEqual(
    [MODE_LABEL.ask, MODE_SHORT.auto_accept_edits, MODE_LABEL.auto, MODE_LABEL.full_access],
    ["Ask", "Accept edits", "Auto", "Full access"],
  );
});

test("plan flips between on and off", () => {
  assert.equal(planToggleValue("off"), "on");
  assert.equal(planToggleValue("on"), "off");
});

test("the more menu holds plan mode but not permissions", () => {
  const input = {
    plan: null,
    recall: null,
    envLabel: "This Mac",
    steerMode: null,
    flip: null,
    capture: { supported: false, busy: false, capture: () => undefined },
    openStash: () => undefined,
    imagesAsFiles: { on: true, set: () => undefined },
  };
  const items = composerMoreItems(input);
  const labels = items.map((item) => item.label);
  const withPlan = composerMoreItems({
    ...input,
    plan: { on: true, busy: false, toggle: () => undefined },
  });
  const plan = withPlan.find((item) => item.id === "plan-mode");

  assert.ok(!labels.some((label) => label.startsWith("Permissions:") || label === "Plan mode"));
  assert.equal(plan?.label, "Plan mode");
  assert.equal(plan?.checked, true);
  assert.ok(labels.includes("Stashed drafts…"));
  assert.equal(items.find((item) => item.id === "images-as-files")?.checked, true);
});

test("codex has plan mode", () => {
  assert.equal(AGENT_SUPPORT.codex.plan, true);
});
