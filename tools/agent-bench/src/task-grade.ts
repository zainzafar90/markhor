import { rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

import type { Grade } from "./run-state.ts";
import { runShell } from "./shell-run.ts";
import {
  applyHeldOut,
  applyPatch,
  cloneForGrade,
  goldPatch,
  prepareBaseRepo,
  sourceRepo,
  type RepoRoots,
} from "./task-repo.ts";
import type { TaskSpec } from "./task-spec.ts";

export class GradeInfraError extends Error {}

export function cacheDir(roots: RepoRoots, task: TaskSpec): string {
  return join(roots.work, "cache", task.cacheKey);
}

export function phaseEnv(roots: RepoRoots, task: TaskSpec, phase: "agent" | "grade") {
  const cache = cacheDir(roots, task);
  const env: Record<string, string> = { BENCH_CACHE: cache, BENCH_PHASE: phase };

  if (phase === "grade") {
    for (const [key, value] of Object.entries(task.gradeEnv)) {
      env[key] = value.replaceAll("${BENCH_CACHE}", cache);
    }
  }

  return env;
}

export async function runSetup(
  roots: RepoRoots,
  task: TaskSpec,
  dir: string,
  phase: "agent" | "grade",
  logPath: string,
): Promise<void> {
  const result = await runShell(task.setup, {
    cwd: dir,
    env: phaseEnv(roots, task, phase),
    timeoutMs: task.setupTimeoutSeconds * 1_000,
    logPath,
  });

  if (result.kind === "timeout") {
    throw new GradeInfraError(`setup timed out after ${result.ms} ms in ${dir}`);
  }

  if (result.code !== 0) {
    throw new GradeInfraError(`setup exited ${result.code} in ${dir}: ${result.tail.slice(-800)}`);
  }
}

/* setup failures are infra; patch and test failures are results */
export async function gradePatch(
  roots: RepoRoots,
  plan: string,
  task: TaskSpec,
  patch: string,
  scratch: string,
  logPath: string,
): Promise<Grade> {
  const baseRepo = await prepareBaseRepo(roots, plan, task);
  const source = await sourceRepo(roots, task);
  const dir = await cloneForGrade(baseRepo, scratch);
  const patchPath = join(scratch, `${task.id}-${Date.now()}.patch`);

  try {
    await writeFile(patchPath, patch);

    /* patch before setup: setup may rewrite lockfiles */
    if (!(await applyPatch(dir, patchPath, patch, task.heldOut))) {
      return { kind: "rejected", reason: "patch_failed", testMs: 0 };
    }

    await runSetup(roots, task, dir, "grade", logPath);
    await applyHeldOut(source, task, dir);

    const result = await runShell(task.test, {
      cwd: dir,
      env: phaseEnv(roots, task, "grade"),
      timeoutMs: task.testTimeoutSeconds * 1_000,
      logPath,
    });

    if (result.kind === "timeout") {
      return { kind: "rejected", reason: "test_timeout", testMs: result.ms };
    }

    return result.code === 0
      ? { kind: "accepted", testMs: result.ms }
      : { kind: "rejected", reason: "tests_failed", testMs: result.ms };
  } finally {
    await rm(dir, { recursive: true, force: true });
    await rm(patchPath, { force: true });
  }
}

export type GoldCheck = { task: string; broken: Grade; gold: Grade; valid: boolean };

/* broken must fail the held-out tests, gold must pass */
export async function checkGold(
  roots: RepoRoots,
  plan: string,
  task: TaskSpec,
  scratch: string,
): Promise<GoldCheck> {
  const logDir = join(roots.work, plan, "gold");
  const broken = await gradePatch(
    roots,
    plan,
    task,
    "",
    scratch,
    join(logDir, `${task.id}-broken.log`),
  );
  const fix = await goldPatch(await sourceRepo(roots, task), task);
  const gold = await gradePatch(
    roots,
    plan,
    task,
    fix,
    scratch,
    join(logDir, `${task.id}-gold.log`),
  );
  const valid =
    broken.kind === "rejected" && broken.reason === "tests_failed" && gold.kind === "accepted";

  return { task: task.id, broken, gold, valid };
}
