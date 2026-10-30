import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { ARMS } from "./arm-spec.ts";
import type { PlanSpec } from "./plan-spec.ts";
import { runPlan } from "./run-exec.ts";
import type { BenchContext } from "./run-handle.ts";
import { planDir, writeAtomic, type BenchPaths } from "./run-store.ts";
import type { RepoRoots } from "./task-repo.ts";
import { loadTask, type TaskSpec } from "./task-spec.ts";
import { harnesses, type MarkhorServer } from "./markhor-client.ts";

const run = promisify(execFile);

async function version(command: string, args: string[], cwd: string): Promise<string> {
  try {
    const { stdout } = await run(command, args, { cwd, timeout: 15_000 });

    return stdout.trim().split("\n")[0] ?? "";
  } catch {
    return "missing";
  }
}

/* recorded once per start, checked against plan pins */
async function recordPins(
  plan: PlanSpec,
  paths: BenchPaths,
  roots: RepoRoots,
  server: MarkhorServer,
) {
  const actual: Record<string, string> = {
    markhor: await version("git", ["rev-parse", "HEAD"], roots.markhorRoot),
    claude: await version("claude", ["--version"], roots.markhorRoot),
    codex: await version("codex", ["--version"], roots.markhorRoot),
    node: process.version,
    harnesses: (await harnesses(server)).join(","),
  };
  const drift = Object.entries(plan.pins).filter(
    ([tool, pin]) => !(actual[tool] ?? "").includes(pin),
  );

  await writeAtomic(
    join(planDir(paths), "pins", `${new Date().toISOString().replaceAll(":", "-")}.json`),
    `${JSON.stringify({ pins: plan.pins, actual }, null, 2)}\n`,
  );

  if (drift.length > 0) {
    throw new Error(
      `version drift from plan pins: ${JSON.stringify(drift)}; actual ${JSON.stringify(actual)}`,
    );
  }

  return actual;
}

function neededHarnesses(plan: PlanSpec, override: string | null): Set<string> {
  if (override !== null) {
    return new Set([override]);
  }

  const needed = new Set<string>();

  for (const arm of plan.arms) {
    const shape = ARMS[arm];

    if (shape.kind === "single") {
      needed.add(shape.agent);
    } else if (shape.kind === "handoff") {
      needed.add(shape.planner).add(shape.implementer);
    } else if (shape.kind === "review") {
      needed.add("claude").add(shape.reviewer);
    }
  }

  return needed;
}

export async function readToken(path: string): Promise<string> {
  const token = (await readFile(path, "utf8")).trim();

  if (!/^[0-9a-f]{16,}$/.test(token)) {
    throw new Error(`${path} does not hold a Markhor token`);
  }

  return token;
}

export async function runCommand(
  plan: PlanSpec,
  roots: RepoRoots,
  tasksDir: string,
  server: MarkhorServer,
  agentOverride: string | null,
): Promise<void> {
  const paths = { work: roots.work, plan: plan.name };
  const enabled = new Set(await harnesses(server));
  const missing = [...neededHarnesses(plan, agentOverride)].filter(
    (harness) => !enabled.has(harness),
  );

  if (missing.length > 0) {
    throw new Error(
      `the server has no ${missing.join(", ")} harness; enabled: ${[...enabled].join(", ")}`,
    );
  }

  const tasks = new Map<string, TaskSpec>();

  for (const id of plan.tasks) {
    tasks.set(id, await loadTask(tasksDir, id));
  }

  console.log("agent-bench: versions", await recordPins(plan, paths, roots, server));

  const context: BenchContext = { server, roots, plan, paths, agentOverride, tasks };

  await runPlan(context);
}
