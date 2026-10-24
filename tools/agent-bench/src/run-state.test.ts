import assert from "node:assert/strict";
import { test } from "node:test";

import { parseRunState } from "./run-state-read.ts";
import {
  advance,
  failInfra,
  newRunState,
  resumeAction,
  StageError,
  withChat,
  type ChatState,
  type RunState,
} from "./run-state.ts";

const NOW = new Date("2026-10-25T00:00:00Z");
const BASE = {
  runId: "r",
  plan: "p",
  task: "t",
  arm: "single-claude" as const,
  repeat: 0,
  attempt: 0,
};

function chat(role: string, owned: boolean, turns: number): ChatState {
  const turn = {
    commandId: "c",
    text: "x",
    sentAtMs: 0,
    runId: null,
    interruptId: null,
    end: null,
    capped: false,
  };

  return {
    role,
    conversationId: role,
    harness: "fake",
    projectId: "p",
    afterSeq: 0,
    owned,
    cwd: null,
    worktreeId: null,
    baseCommit: null,
    subagentsAccepted: null,
    turns: Array.from({ length: turns }, () => turn),
  };
}

function at(stage: RunState["stage"], attempt = 0): RunState {
  return { ...newRunState({ ...BASE, attempt }, null, NOW), stage };
}

test("stages only move forward", () => {
  const state = newRunState(BASE, null, NOW);
  const agent = advance(state, "agent", NOW);

  assert.equal(advance(advance(agent, "patched", NOW), "graded", NOW).stage, "graded");
  assert.throws(() => advance(state, "graded", NOW), StageError);
  assert.throws(() => advance(at("graded"), "agent", NOW), StageError);
  assert.throws(() => advance(at("infra_failed"), "agent", NOW), StageError);
});

test("an infra failure keeps the error", () => {
  const failed = failInfra(at("agent"), "server down", NOW);

  assert.equal(failed.stage, "infra_failed");
  assert.equal(failed.infraError, "server down");
  assert.throws(() => failInfra(at("graded"), "late", NOW), StageError);
});

test("resume skips graded runs and continues unfinished ones", () => {
  assert.deepEqual(resumeAction(null, 2), { kind: "continue" });
  assert.deepEqual(resumeAction(at("graded"), 2), { kind: "skip" });
  assert.deepEqual(resumeAction(at("agent"), 2), { kind: "continue" });
  assert.deepEqual(resumeAction(at("patched"), 2), { kind: "continue" });
});

test("only infra failures rerun, at most the plan's reruns", () => {
  assert.deepEqual(resumeAction(at("infra_failed", 0), 2), { kind: "rerun", attempt: 1 });
  assert.deepEqual(resumeAction(at("infra_failed", 1), 2), { kind: "rerun", attempt: 2 });
  assert.equal(resumeAction(at("infra_failed", 2), 2).kind, "give_up");
  assert.equal(resumeAction(at("infra_failed", 0), 0).kind, "give_up");
});

test("a review whose author already took the fix turn is not rerun", () => {
  const used = withChat({ ...at("infra_failed"), arm: "review" }, chat("author", false, 2));
  const fresh = withChat({ ...at("infra_failed"), arm: "review" }, chat("author", false, 1));

  assert.equal(resumeAction(used, 2).kind, "give_up");
  assert.equal(resumeAction(fresh, 2).kind, "rerun");
});

test("withChat replaces in place and appends new roles", () => {
  const state = withChat(
    withChat(at("agent"), chat("planner", true, 0)),
    chat("implementer", true, 0),
  );
  const updated = withChat(state, chat("planner", true, 1));

  assert.deepEqual(
    updated.chats.map((item) => [item.role, item.turns.length]),
    [
      ["planner", 1],
      ["implementer", 0],
    ],
  );
});

test("a saved state reads back unchanged", () => {
  const state = withChat(
    { ...at("graded"), grade: { kind: "accepted", testMs: 5 } },
    chat("a", true, 1),
  );

  assert.deepEqual(parseRunState(JSON.parse(JSON.stringify(state)), "state"), state);
  assert.throws(() => parseRunState({ ...state, stage: "done" }, "state"));
});
