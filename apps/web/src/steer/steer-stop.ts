import { useSyncExternalStore } from "react";

import { createSubscribers } from "../state/store-subscribers.ts";

/* runs this device sent Stop for */
const stopped = new Set<string>();

const subscribers = createSubscribers();

export function markStopping(runId: string): void {
  stopped.add(runId);
  subscribers.notify();
}

export function clearStopping(runId: string): void {
  stopped.delete(runId);
  subscribers.notify();
}

export function useStopping(runId: string | null): boolean {
  return useSyncExternalStore(subscribers.subscribe, () => runId !== null && stopped.has(runId));
}
