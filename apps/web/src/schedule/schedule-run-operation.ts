import { uuidV7 } from "../api/uuid-v7.ts";
import { ContractViolation } from "../contract/contract-reader.ts";
import { createKeyedRecords } from "../send/keyed-record-store.ts";
import type { StorageLike } from "../send/send-record.ts";

/* the click's time in ms */
const stamps = createKeyedRecords<number>({
  prefix: "markhor.schedule-run-now:",
  read(value) {
    if (typeof value !== "number" || !Number.isFinite(value)) {
      throw new ContractViolation("run stamp is not a number");
    }

    return value;
  },
  encode: String,
});

/* shorter than server's 30-day receipt */
export const OPERATION_DAYS = 7;

export type RunOperation = { kind: "ready"; id: string } | { kind: "unsaved" };

/* stale records that remain are skipped later */
function dropStale(storage: StorageLike, key: string): void {
  const removed = stamps.remove(storage, key);

  if (removed.kind === "failed") {
    console.error("markhor: could not drop an old run", removed.error);
  }
}

/* one record per click, kept until answered */
export function createRunOperations(storage: StorageLike | null, now: () => number = Date.now) {
  const expired = (stamp: number): boolean => now() - stamp > OPERATION_DAYS * 86_400_000;

  return {
    /* oldest unanswered click, else a new safely kept */
    begin(taskId: string): RunOperation {
      if (storage === null) {
        return { kind: "unsaved" };
      }

      const idStart = stamps.key(taskId, "").length;
      const open: Array<{ id: string; at: number }> = [];

      for (const stored of stamps.list(storage, taskId)) {
        if (stored.kind === "valid" && !expired(stored.record)) {
          open.push({ id: stored.key.slice(idStart), at: stored.record });
        } else {
          dropStale(storage, stored.key);
        }
      }

      const oldest = open.toSorted((a, b) => a.at - b.at)[0];

      if (oldest !== undefined) {
        return { kind: "ready", id: oldest.id };
      }

      const id = uuidV7();
      const saved = stamps.save(storage, stamps.key(taskId, id), now());

      if (saved.kind === "failed") {
        console.error("markhor: could not keep the run", saved.error);

        return { kind: "unsaved" };
      }

      return { kind: "ready", id };
    },
    /* only the answered click's record goes */
    settled(taskId: string, id: string): void {
      const removed = storage === null ? null : stamps.remove(storage, stamps.key(taskId, id));

      if (removed?.kind === "failed") {
        console.error("markhor: could not clear the run", removed.error);
      }
    },
  };
}

export type RunOperations = ReturnType<typeof createRunOperations>;
