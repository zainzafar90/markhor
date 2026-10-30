import { rm } from "node:fs/promises";
import { join } from "node:path";

import { reviewProjectId, runId, type RunKey } from "./bench-ids.ts";
import { plannedCells, type PlannedRun } from "./plan-spec.ts";
import { runArm } from "./run-arms.ts";
import { cleanupChat } from "./run-chat.ts";
import { RunHandle, type BenchContext } from "./run-handle.ts";
import { advance, failInfra, newRunState, resumeAction, type RunState } from "./run-state.ts";
import { loadState, readTextIfExists, runDir, saveState } from "./run-store.ts";
import { gradePatch } from "./task-grade.ts";
import { prepareBaseRepo } from "./task-repo.ts";
import { markhorCall } from "./markhor-client.ts";

function keyOf(context: BenchContext, run: PlannedRun, attempt: number): RunKey {
  return { plan: context.plan.name, task: run.task, arm: run.arm, repeat: run.repeat, attempt };
}

function baseOf(key: RunKey, run: PlannedRun) {
  return {
    runId: runId(key),
    plan: key.plan,
    task: run.task,
    arm: run.arm,
    repeat: run.repeat,
    attempt: key.attempt,
  };
}

/* newest attempt that should run, or its final state */
async function pickAttempt(context: BenchContext, run: PlannedRun) {
  for (let attempt = 0; ; attempt += 1) {
    const key = keyOf(context, run, attempt);
    const state = await loadState(runDir(context.paths, key));
    const action = resumeAction(state, context.plan.maxInfraReruns);

    if (action.kind === "rerun") {
      continue;
    }

    return { key, state, action };
  }
}

async function drive(handle: RunHandle): Promise<void> {
  const { roots, plan } = handle.context;

  if (handle.state.stage === "new") {
    await prepareBaseRepo(roots, plan.name, handle.task);
    await handle.update((state) => advance(state, "agent", new Date()));
  }

  if (handle.state.stage === "agent") {
    await runArm(handle);
    await handle.update((state) => advance(state, "patched", new Date()));
  }

  if (handle.state.stage === "patched") {
    const patch = (await readTextIfExists(join(handle.dir, "final.patch"))) ?? "";
    const scratch = join(handle.dir, "grade");
    const grade = await gradePatch(
      roots,
      plan.name,
      handle.task,
      patch,
      scratch,
      join(handle.dir, "grade.log"),
    );

    await rm(scratch, { recursive: true, force: true });
    await handle.update((state) => ({ ...advance(state, "graded", new Date()), grade }));
  }
}

export async function executeRun(context: BenchContext, run: PlannedRun): Promise<RunState> {
  const task = context.tasks.get(run.task);

  if (task === undefined) {
    throw new Error(`task ${run.task} is not loaded`);
  }

  const { key, state, action } = await pickAttempt(context, run);

  if (action.kind === "give_up" || action.kind === "skip") {
    if (action.kind === "give_up") {
      console.warn(
        `agent-bench: giving up on ${run.task} ${run.arm} r${run.repeat}: ${action.reason}`,
      );
    }

    return state ?? newRunState(baseOf(key, run), context.agentOverride, new Date());
  }

  const dir = runDir(context.paths, key);
  const fresh = state ?? newRunState(baseOf(key, run), context.agentOverride, new Date());

  if (state === null) {
    await saveState(dir, fresh);
  }

  const handle = new RunHandle(context, task, dir, fresh);

  console.log(
    `agent-bench: ${run.task} ${run.arm} r${run.repeat} a${key.attempt} from ${fresh.stage}`,
  );

  try {
    await drive(handle);
  } catch (error) {
    console.error(`agent-bench: infra failure in ${run.task} ${run.arm}:`, error);
    await handle.update((current) => failInfra(current, String(error).slice(0, 2_000), new Date()));
  }

  if (
    handle.state.stage === "infra_failed" &&
    resumeAction(handle.state, context.plan.maxInfraReruns).kind === "rerun"
  ) {
    return executeRun(context, run);
  }

  return handle.state;
}

/* every attempt's owned chats, then the review project */
async function cleanupCell(context: BenchContext, cell: PlannedRun[]): Promise<void> {
  for (const run of cell) {
    for (let attempt = 0; attempt <= context.plan.maxInfraReruns; attempt += 1) {
      const dir = runDir(context.paths, keyOf(context, run, attempt));
      const state = await loadState(dir);

      if (state === null || state.cleaned) {
        continue;
      }

      try {
        let removed = true;

        for (const chat of state.chats) {
          removed = (await cleanupChat(context.server, chat)) && removed;
        }

        if (state.arm === "review" && state.chats.some((chat) => chat.role === "reviewer")) {
          await markhorCall(
            context.server,
            "POST",
            `/v1/projects/${reviewProjectId(state.runId)}/remove`,
          );
        }

        if (removed && (state.stage === "graded" || state.stage === "infra_failed")) {
          await saveState(dir, { ...state, cleaned: true, updatedAt: new Date().toISOString() });
        }
      } catch (error) {
        console.warn(
          `agent-bench: cleanup of ${state.runId} failed; it is retried next start:`,
          error,
        );
      }
    }
  }
}

async function executeCell(context: BenchContext, cell: PlannedRun[]): Promise<void> {
  for (const run of cell) {
    await executeRun(context, run);
  }

  await cleanupCell(context, cell);
}

export async function runPlan(context: BenchContext): Promise<void> {
  const queue = plannedCells(context.plan);
  const workers = Array.from({ length: context.plan.concurrency }, async () => {
    for (let cell = queue.shift(); cell !== undefined; cell = queue.shift()) {
      await executeCell(context, cell);
    }
  });

  await Promise.all(workers);
}
