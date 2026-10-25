import { useSyncExternalStore } from "react";

/* runs this device sent Stop for */
const stopped = new Set<string>();

const listeners = new Set<() => void>();

export function markStopping(runId: string): void {
  stopped.add(runId);
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function useStopping(runId: string | null): boolean {
  return useSyncExternalStore(subscribe, () => runId !== null && stopped.has(runId));
}
