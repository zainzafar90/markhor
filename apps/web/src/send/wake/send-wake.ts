import type { OutboxEntry } from "../send-entry.ts";

export type WaitingRetry = { key: string; next: number };

export function unauthorizedKeys(entries: ReadonlyMap<string, OutboxEntry>): string[] {
  return [...entries]
    .filter(
      ([, entry]) =>
        entry.kind === "pending" &&
        entry.state.kind === "blocked" &&
        entry.state.code === "unauthorized",
    )
    .map(([key]) => key);
}

/* rate-limited waits keep the server's delay */
export function waitingRetries(
  entries: ReadonlyMap<string, OutboxEntry>,
  timers: ReadonlyMap<string, unknown>,
): WaitingRetry[] {
  const waiting: WaitingRetry[] = [];

  for (const [key, entry] of entries) {
    if (
      entry.kind === "pending" &&
      entry.state.kind === "unconfirmed" &&
      !entry.state.rateLimited &&
      timers.has(key)
    ) {
      waiting.push({ key, next: entry.state.attempt + 1 });
    }
  }

  return waiting;
}
