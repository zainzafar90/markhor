import { uuidV7 } from "../api/uuid-v7.ts";
import { keysWithPrefix } from "../send/keys-with-prefix.ts";
import type { StorageLike } from "../send/send-record.ts";

const PREFIX = "zenro.schedule-run-now:";

/* shorter than the server's 30-day receipt, so a retry never outlives it */
export const OPERATION_DAYS = 7;

export type RunOperation = { kind: "ready"; id: string } | { kind: "unsaved" };

/* one record per click, kept until the server answers that click, even across a reload */
export function createRunOperations(storage: StorageLike | null, now: () => number = Date.now) {
  const expired = (stamp: number): boolean => now() - stamp > OPERATION_DAYS * 86_400_000;

  return {
    /* the oldest click the server has not answered, or a new one that is safely kept */
    begin(taskId: string): RunOperation {
      if (storage === null) {
        return { kind: "unsaved" };
      }

      const prefix = `${PREFIX}${taskId}:`;
      const open: Array<{ id: string; at: number }> = [];

      for (const key of keysWithPrefix(storage, prefix)) {
        const at = Number(storage.getItem(key));

        if (Number.isFinite(at) && !expired(at)) {
          open.push({ id: key.slice(prefix.length), at });
        } else {
          storage.removeItem(key);
        }
      }

      const oldest = open.toSorted((a, b) => a.at - b.at)[0];

      if (oldest !== undefined) {
        return { kind: "ready", id: oldest.id };
      }

      const id = uuidV7();

      try {
        storage.setItem(prefix + id, String(now()));
      } catch (failure) {
        console.error("zenro: could not keep the run", failure);

        return { kind: "unsaved" };
      }

      return { kind: "ready", id };
    },
    /* only the answered click's record goes */
    settled(taskId: string, id: string): void {
      try {
        storage?.removeItem(`${PREFIX}${taskId}:${id}`);
      } catch (failure) {
        console.error("zenro: could not clear the run", failure);
      }
    },
  };
}

export type RunOperations = ReturnType<typeof createRunOperations>;
