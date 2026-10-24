import { createContext, useContext, useSyncExternalStore } from "react";

import type { OutboxEntry } from "../send/send-entry.ts";
import type { SyncSnapshot } from "../sync/sync-session.ts";
import type { AppSession } from "./app-session.ts";

export const AppSessionContext = createContext<AppSession | null>(null);

export function useAppSession(): AppSession {
  const session = useContext(AppSessionContext);

  if (!session) {
    throw new Error("useAppSession needs an AppSessionContext provider");
  }

  return session;
}

export function useSyncSnapshot(): SyncSnapshot {
  const { sync } = useAppSession();

  return useSyncExternalStore(sync.subscribe, sync.snapshot);
}

export function useOutboxEntries(): readonly OutboxEntry[] {
  const { outbox } = useAppSession();

  return useSyncExternalStore(outbox.subscribe, outbox.entries);
}
