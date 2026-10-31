import type { ProjectScript, ScriptRun } from "../contract/workspace/project-script-contract.ts";

export type ScriptRow = { script: ProjectScript | null; run: ScriptRun | undefined };

export function scriptRows(
  scripts: readonly ProjectScript[],
  runs: readonly ScriptRun[],
): ScriptRow[] {
  const rows: ScriptRow[] = scripts.map((script) => ({
    script,
    run: runs.find((run) => run.name === script.name),
  }));

  for (const run of runs) {
    if (run.status === "running" && !scripts.some((script) => script.name === run.name)) {
      rows.push({ script: null, run });
    }
  }

  return rows;
}
