import assert from "node:assert/strict";
import { test } from "node:test";

import type { OnboardingProjectItem } from "./onboarding-project.tsx";
import { startSetup } from "./onboarding-start.ts";

const PROJECT: OnboardingProjectItem = {
  envKey: "local",
  envLabel: "This Mac",
  projectId: "p1",
  name: "app",
};

function run(first: OnboardingProjectItem | undefined): string[] {
  const calls: string[] = [];

  startSetup({
    first,
    finish: () => calls.push("finish"),
    onStartChat: (project) => calls.push(`chat:${project.projectId}`),
    onAddProject: () => calls.push("add"),
  });

  return calls;
}

test("start with a project finishes setup then opens a chat in it", () => {
  assert.deepEqual(run(PROJECT), ["finish", "chat:p1"]);
});

test("start without a project finishes setup then asks for one", () => {
  assert.deepEqual(run(undefined), ["finish", "add"]);
});
