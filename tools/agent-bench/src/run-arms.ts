import { existsSync } from "node:fs";
import { rename } from "node:fs/promises";
import { join } from "node:path";

import {
  ARMS,
  fixPrompt,
  implementPrompt,
  planPrompt,
  reviewPrompt,
  type Agent,
} from "./arm-spec.ts";
import { reviewProjectId, runId, taskProjectId } from "./bench-ids.ts";
import { ensureChat, openProject } from "./chat-create.ts";
import { runTurn, savePatch } from "./run-chat.ts";
import type { RunHandle } from "./run-handle.ts";
import { chatByRole, withChat, type RunState } from "./run-state.ts";
import { loadState, readTextIfExists, runDir, writeAtomic } from "./run-store.ts";
import { applyPatch, baseRepoPath, cloneForGrade, commitAll } from "./task-repo.ts";

export const REVIEW_MODE = "worktree-on-candidate-commit";

async function taskProject(handle: RunHandle): Promise<string> {
  const { roots, plan, server } = handle.context;
  const id = taskProjectId(plan.name, handle.task.id);

  await openProject(
    server,
    id,
    baseRepoPath(roots, plan.name, handle.task.id),
    `bench ${handle.task.id}`,
  );

  return id;
}

async function single(handle: RunHandle, agent: Agent): Promise<string> {
  const project = await taskProject(handle);

  await ensureChat(handle, "author", agent, project);
  await runTurn(handle, "author", 0, handle.task.prompt, true);

  return savePatch(handle, "author");
}

async function handoff(handle: RunHandle, planner: Agent, implementer: Agent): Promise<string> {
  const project = await taskProject(handle);

  await ensureChat(handle, "planner", planner, project);

  const plan = await runTurn(handle, "planner", 0, planPrompt(handle.task.prompt), true);

  await ensureChat(handle, "implementer", implementer, project);
  await runTurn(handle, "implementer", 0, implementPrompt(handle.task.prompt, plan.text), true);

  return savePatch(handle, "implementer");
}

/* the latest graded single-claude attempt of this cell */
async function authorRun(handle: RunHandle): Promise<{ state: RunState; dir: string }> {
  const { plan, paths } = handle.context;

  for (let attempt = plan.maxInfraReruns; attempt >= 0; attempt -= 1) {
    const key = {
      plan: plan.name,
      task: handle.task.id,
      arm: "single-claude",
      repeat: handle.state.repeat,
      attempt,
    };
    const dir = runDir(paths, key);
    const state = await loadState(dir);

    if (state !== null && state.runId === runId(key) && state.stage === "graded") {
      return { state, dir };
    }
  }

  throw new Error(
    `no graded single-claude run for ${handle.task.id} repeat ${handle.state.repeat}`,
  );
}

async function reviewRepo(handle: RunHandle, candidate: string): Promise<string> {
  const { roots, plan } = handle.context;
  const dir = join(handle.dir, "review-repo");

  if (existsSync(join(dir, ".git"))) {
    return dir;
  }

  const patchPath = join(handle.dir, "candidate.patch");
  const clone = await cloneForGrade(
    baseRepoPath(roots, plan.name, handle.task.id),
    join(handle.dir, "review-tmp"),
  );

  await writeAtomic(patchPath, candidate);

  if (!(await applyPatch(clone, patchPath, candidate))) {
    throw new Error("the candidate patch does not apply to the base");
  }

  await commitAll(clone, "candidate change under review");
  await rename(clone, dir);

  return dir;
}

async function review(handle: RunHandle, reviewer: Agent): Promise<string> {
  const author = await authorRun(handle);
  const authorChat = chatByRole(author.state, "author");
  const candidate = await readTextIfExists(join(author.dir, "final.patch"));

  if (authorChat === null || candidate === null) {
    throw new Error("the single-claude run has no author chat or patch");
  }

  if (chatByRole(handle.state, "author") === null) {
    await handle.update((state) =>
      withChat({ ...state, reviewMode: REVIEW_MODE }, { ...authorChat, owned: false }),
    );
  }

  const repo = await reviewRepo(handle, candidate);
  const project = reviewProjectId(handle.state.runId);

  await openProject(handle.context.server, project, repo, `bench review ${handle.task.id}`);
  await ensureChat(handle, "reviewer", reviewer, project);

  const findings = await runTurn(handle, "reviewer", 0, reviewPrompt(handle.task.prompt), false);

  await runTurn(handle, "author", 1, fixPrompt(findings.text), false);

  return savePatch(handle, "author");
}

/* returns the final patch of the arm */
export async function runArm(handle: RunHandle): Promise<string> {
  const shape = ARMS[handle.state.arm];

  switch (shape.kind) {
    case "single":
      return single(handle, shape.agent);
    case "handoff":
      return handoff(handle, shape.planner, shape.implementer);
    case "review":
      return review(handle, shape.reviewer);
    case "disabled":
      throw new Error(`arm ${handle.state.arm} is disabled: ${shape.reason}`);
  }
}
