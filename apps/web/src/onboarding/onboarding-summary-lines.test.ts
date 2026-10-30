import assert from "node:assert/strict";
import { test } from "node:test";

import { onboardingSummary } from "./onboarding-summary-lines.ts";

test("the summary has one row per area, in the order of the flow", () => {
  const lines = onboardingSummary({
    choice: { kind: "dark" },
    themes: [],
    infos: [{ key: "vps", label: "VPS", current: true, status: "online" }],
    machines: [{ key: "vps", label: "VPS", scan: { kind: "asleep" }, acp: [] }],
    projects: [{ envKey: "vps", envLabel: "VPS", projectId: "p1", name: "markhor" }],
    projectsKnown: true,
  });

  assert.deepEqual(lines, [
    { label: "Look", value: "Dark" },
    { label: "Machine", value: "VPS" },
    { label: "Agents", value: "None yet" },
    { label: "Project", value: "markhor" },
  ]);
});

test("without a project the last row says None yet", () => {
  const lines = onboardingSummary({
    choice: { kind: "system" },
    themes: [],
    infos: [],
    machines: [],
    projects: [],
    projectsKnown: true,
  });

  assert.equal(lines.at(-1)?.value, "None yet");
});

test("projects not read yet are never reported as none", () => {
  const lines = onboardingSummary({
    choice: { kind: "system" },
    themes: [],
    infos: [],
    machines: [],
    projects: [],
    projectsKnown: false,
  });

  assert.equal(lines.at(-1)?.value, "Not checked yet");
});
