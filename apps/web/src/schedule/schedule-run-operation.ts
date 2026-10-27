import { uuidV7 } from "../api/uuid-v7.ts";
import type { SettingStorage } from "../settings/device-storage.ts";

const PREFIX = "zenro.schedule-run-now:";

/* one id per click, kept until the server answers, even across a reload */
export function createRunOperations(storage: SettingStorage | null) {
  const memory = new Map<string, string>();

  return {
    current(taskId: string): string {
      let kept: string | null = null;

      try {
        kept = storage?.getItem(PREFIX + taskId) ?? null;
      } catch (failure) {
        console.error("zenro: could not read the pending run", failure);
      }

      const operation = kept ?? memory.get(taskId) ?? uuidV7();

      memory.set(taskId, operation);

      try {
        storage?.setItem(PREFIX + taskId, operation);
      } catch (failure) {
        console.error("zenro: could not keep the pending run", failure);
      }

      return operation;
    },
    settled(taskId: string): void {
      memory.delete(taskId);

      try {
        storage?.removeItem(PREFIX + taskId);
      } catch (failure) {
        console.error("zenro: could not clear the pending run", failure);
      }
    },
  };
}

export type RunOperations = ReturnType<typeof createRunOperations>;
