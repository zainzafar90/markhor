import { fail, readExact, readUuid } from "../contract-reader.ts";

export type ActiveRun = { run_id: string; started_at: string };

/* mirrors crates/contract/src/block.rs ActiveRun */
export function readActiveRun(value: unknown, path: string): ActiveRun {
  const run = readExact(value, path, ["run_id", "started_at"]);
  const startedAt = run.str("started_at");

  if (Number.isNaN(Date.parse(startedAt))) {
    return fail(`${path}.started_at`, "expected timestamp");
  }

  return { run_id: readUuid(run, "run_id"), started_at: startedAt };
}
