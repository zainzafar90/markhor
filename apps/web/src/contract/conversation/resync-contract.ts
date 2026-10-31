import { readExact, readUuid } from "../contract-reader.ts";

export type ResyncRequired = {
  environment_id: string;
  journal_generation: number;
  reason: string;
};

export function readResyncRequired(value: unknown): ResyncRequired {
  const resync = readExact(value, "resync", ["environment_id", "journal_generation", "reason"]);

  return {
    environment_id: readUuid(resync, "environment_id"),
    journal_generation: resync.uint("journal_generation"),
    reason: resync.str("reason"),
  };
}
