import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createIntakeClient } from "./intake-api";
import {
  StorageUnavailable,
  UNAVAILABLE_STORAGE,
  createPendingStore,
  type KeyValueStorage,
  type PendingRecord,
} from "./pending-store";
import {
  takeSnapshot,
  visibleFor,
  type LiveConnection,
  type RecordSnapshot,
} from "./record-snapshot";
import { check, recordIntent, send } from "./submission";
import type { Target } from "./target";

/** Target plus a device token held only in memory; `id` is unique per connect. */
export type Connection = { target: Target; token: string; id: number };
export type Activity = "sending" | "checking";

let connectionCount = 0;
export function newConnection(target: Target, token: string): Connection {
  connectionCount += 1;
  return { target, token, id: connectionCount };
}

export function browserStorage(kind: "localStorage" | "sessionStorage"): KeyValueStorage {
  try {
    return window[kind];
  } catch {
    return UNAVAILABLE_STORAGE;
  }
}

/** Queue data is cached per target *and* environment, never shared across a swap. */
export function queueKey(targetKey: string, environmentId: string) {
  return ["intake-queue", targetKey, environmentId] as const;
}

/**
 * `target` is the selected server and conversation; its local records and
 * drafts show even before connecting, for example after a reload while the
 * server is down. `connection` adds the in-memory token. Sending, checking
 * and retrying also need the server environment verified for that
 * connection.
 */
export function useIntake(target: Target | null, connection: Connection | null) {
  const queryClient = useQueryClient();
  const store = useMemo(() => createPendingStore(browserStorage("localStorage")), []);
  const client = useMemo(
    () =>
      connection
        ? createIntakeClient({ target: connection.target, token: connection.token })
        : null,
    [connection],
  );
  const targetKey = (connection?.target ?? target)?.key ?? null;
  // 0 is the offline view of the selected target; each connect has its own ID.
  const connectionId = connection?.id ?? 0;
  // Async work started under one connection must never paint into another.
  const live = useRef<LiveConnection>({ id: null, key: null });
  live.current = { id: connectionId, key: targetKey };

  const environment = useQuery({
    queryKey: ["intake-environment", targetKey, connectionId],
    queryFn: ({ signal }) => client!.environment(signal),
    enabled: client !== null,
    retry: false,
    staleTime: Infinity,
  });
  const environmentId = environment.data?.environment_id ?? null;

  const [snapshot, setSnapshot] = useState<RecordSnapshot>({
    connectionId: null,
    list: [],
    unreadable: [],
  });
  const [activity, setActivity] = useState<ReadonlyMap<string, Activity>>(new Map());
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(() => setSnapshot(takeSnapshot(store, live.current)), [store]);

  useEffect(() => {
    refresh();
    // Other tabs write their own records; show them, never act on them.
    window.addEventListener("storage", refresh);
    return () => window.removeEventListener("storage", refresh);
  }, [refresh, connectionId, targetKey]);

  const run = useCallback(
    async (record: PendingRecord, kind: Activity, action: () => Promise<PendingRecord>) => {
      const startedUnder = live.current.id;
      setActivity((current) => new Map(current).set(record.commandId, kind));
      try {
        const next = await action();
        if (next.state === "accepted") {
          void queryClient.invalidateQueries({
            queryKey: queueKey(next.targetKey, next.environmentId),
          });
        }
      } catch (problem) {
        if (live.current.id === startedUnder) {
          setError(problem instanceof Error ? problem.message : "Something went wrong");
        }
      } finally {
        setActivity((current) => {
          const next = new Map(current);
          next.delete(record.commandId);
          return next;
        });
        refresh(); // reads the *current* target, not the one this work started under
      }
    },
    [queryClient, refresh],
  );

  // Connecting only *asks* about unconfirmed commands (GET). It never resends.
  useEffect(() => {
    if (!client || !targetKey || !environmentId) return;
    const deps = { store, client, environmentId };
    for (const record of store.list(targetKey)) {
      const sentHere = record.environmentId === environmentId && record.attempts.length > 0;
      if (record.state === "unconfirmed" && sentHere) {
        void run(record, "checking", () => check(deps, record));
      }
    }
  }, [client, environmentId, run, store, targetKey]);

  /** Explicit user send. Resolves true once the intention is durably recorded. */
  const queueNew = useCallback(
    async (text: string): Promise<boolean> => {
      if (!client || !connection || !environmentId) {
        setError("The server environment is not known yet, so nothing was sent.");
        return false;
      }
      setError(null);
      const binding = {
        targetKey: connection.target.key,
        conversationId: connection.target.conversationId,
        environmentId,
      };
      let record: PendingRecord;
      try {
        record = await recordIntent(store, binding, text);
      } catch (problem) {
        setError(
          problem instanceof StorageUnavailable
            ? "This browser could not save a durable copy, so nothing was sent."
            : problem instanceof Error
              ? problem.message
              : "Could not queue this message",
        );
        return false;
      }
      refresh();
      void run(record, "sending", () => send({ store, client, environmentId }, record));
      return true;
    },
    [client, connection, environmentId, refresh, run, store],
  );

  const act = useCallback(
    (record: PendingRecord, kind: Activity) => {
      if (!client || !environmentId) return;
      setError(null);
      const deps = { store, client, environmentId };
      void run(record, kind, () => (kind === "sending" ? send(deps, record) : check(deps, record)));
    },
    [client, environmentId, run, store],
  );

  const dismiss = useCallback(
    (record: PendingRecord) => {
      store.dismiss(record);
      refresh();
    },
    [refresh, store],
  );

  const current = visibleFor(snapshot, connectionId);
  return {
    client,
    environment,
    environmentId,
    records: current.list,
    unreadable: current.unreadable,
    activity,
    error,
    clearError: () => setError(null),
    queueNew,
    retry: (record: PendingRecord) => act(record, "sending"),
    checkNow: (record: PendingRecord) => act(record, "checking"),
    dismiss,
  };
}
