import assert from "node:assert/strict";
import test from "node:test";

import type { Machine } from "./onboarding-agents-model.ts";
import { stepLine, welcomeNote } from "./onboarding-lines.ts";

const CHECKING: Machine = { key: "vps", label: "VPS", scan: { kind: "checking", slow: false }, acp: [] };
const ASLEEP: Machine = { key: "mac", label: "Mac", scan: { kind: "asleep" }, acp: [] };

test("with one machine the agents line is that machine's own line, so it is not said twice", () => {
  assert.equal(
    stepLine("agents", { machines: [CHECKING], hasProject: false, nativeNotices: false }),
    "Looking for agents on VPS…",
  );
});

test("with several machines the agents line is general and each machine says its own", () => {
  assert.equal(
    stepLine("agents", { machines: [CHECKING, ASLEEP], hasProject: false, nativeNotices: false }),
    "Sign in to any agent you want to use.",
  );
});

test("done asks for a chat when a project exists and for a project when none does", () => {
  assert.equal(
    stepLine("done", { machines: [], hasProject: true, nativeNotices: false }),
    "Pick a project and start a chat.",
  );
  assert.equal(
    stepLine("done", { machines: [], hasProject: false, nativeNotices: false }),
    "Add a project to start your first chat.",
  );
});

test("the other steps use their fixed copy", () => {
  assert.equal(
    stepLine("look", { machines: [], hasProject: false, nativeNotices: false }),
    "Pick a look. Change it any time in Settings.",
  );
  assert.equal(
    stepLine("welcome", { machines: [], hasProject: false, nativeNotices: false }),
    "Run Claude Code, Codex, OpenCode and Pi together, in one place.",
  );
});

test("the welcome note counts the steps of the flow in use, in words", () => {
  assert.equal(welcomeNote(5), "Five short steps. Markhor does most of the looking.");
  assert.equal(welcomeNote(2), "Two short steps. Markhor does most of the looking.");
  assert.equal(welcomeNote(1), "One short step. Markhor does most of the looking.");
});

test("the notifications lead says what the desktop app really does", () => {
  const context = { machines: [], hasProject: false };

  assert.equal(
    stepLine("notifications", { ...context, nativeNotices: true }),
    "Hear when a chat needs you.",
  );
  assert.equal(
    stepLine("notifications", { ...context, nativeNotices: false }),
    "Hear when a run finishes, fails or needs you.",
  );
});
