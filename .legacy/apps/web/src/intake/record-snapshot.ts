// Which pending records a view may show. Snapshots are tagged with the
// connection they were read for, so work that finishes after the user
// switched server or conversation can never paint its records into the new
// connection's view.

import type { PendingRecord, PendingStore } from "./pending-store";

export type LiveConnection = { id: number | null; key: string | null };
export type RecordSnapshot = {
  connectionId: number | null;
  list: PendingRecord[];
  unreadable: string[];
};

/** Reads for whatever connection is live *now*, not the one some work began under. */
export function takeSnapshot(store: PendingStore, live: LiveConnection): RecordSnapshot {
  return {
    connectionId: live.id,
    list: live.key ? store.list(live.key) : [],
    unreadable: live.key ? store.unreadable(live.key) : [],
  };
}

export function visibleFor(
  snapshot: RecordSnapshot,
  connectionId: number | null,
): Pick<RecordSnapshot, "list" | "unreadable"> {
  return snapshot.connectionId === connectionId ? snapshot : { list: [], unreadable: [] };
}
