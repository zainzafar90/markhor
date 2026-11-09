import { fail, readExact, readOptionalUuid, readUuid } from "../contract-reader.ts";

/* command_id absent from older servers */
export type ActiveRun = { run_id: string; started_at: string; command_id?: string };

/* mirrors crates/contract/src/block.rs ActiveRun */
export function readActiveRun(value: unknown, path: string): ActiveRun {
  const run = readExact(value, path, ["run_id", "started_at"], ["command_id"]);
  const startedAt = run.str("started_at");

  if (Number.isNaN(Date.parse(startedAt))) {
    return fail(`${path}.started_at`, "expected timestamp");
  }

  const commandId = readOptionalUuid(run, "command_id");

  return {
    run_id: readUuid(run, "run_id"),
    started_at: startedAt,
    ...(commandId !== null && { command_id: commandId }),
  };
}
