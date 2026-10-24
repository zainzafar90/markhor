import { join } from "node:path";

import { writeAtomic } from "./run-store.ts";
import { checkGold, type GoldCheck } from "./task-grade.ts";
import type { RepoRoots } from "./task-repo.ts";
import { loadTask } from "./task-spec.ts";

function describe(check: GoldCheck): string {
  const broken = check.broken.kind === "accepted" ? "passed" : check.broken.reason;
  const gold = check.gold.kind === "accepted" ? "passed" : check.gold.reason;

  return `${check.valid ? "ok  " : "FAIL"} ${check.task}: broken ${broken}, gold ${gold}`;
}

/* exit code 1 when any task is not a fair test */
export async function goldCommand(roots: RepoRoots, tasksDir: string, ids: string[]) {
  const checks: GoldCheck[] = [];

  for (const id of ids) {
    const task = await loadTask(tasksDir, id);

    console.log(`agent-bench: gold check ${id}`);

    try {
      const check = await checkGold(roots, "gold", task, join(roots.work, "gold", "scratch"));

      checks.push(check);
      console.log(describe(check));
    } catch (error) {
      console.error(`FAIL ${id}: ${String(error)}`);
      process.exitCode = 1;
    }
  }

  await writeAtomic(
    join(roots.work, "gold", `gold-${new Date().toISOString().replaceAll(":", "-")}.json`),
    `${JSON.stringify(checks, null, 2)}\n`,
  );

  if (checks.some((check) => !check.valid)) {
    process.exitCode = 1;
  }
}
