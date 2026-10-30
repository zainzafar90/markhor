import { useMemo, useSyncExternalStore } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { Pairing } from "./environment-pairing.ts";
import { subscribeAll } from "./environments-context.tsx";
import { machineLabeled, parseMachineNames } from "./machine-label.ts";

/* labels start as the address and settle when each server answers */
export function useMachineLabels(
  sessions: readonly AppSession[],
  pairings: readonly Pairing[],
): AppSession[] {
  const subscribe = useMemo(() => subscribeAll(sessions), [sessions]);
  const names = useSyncExternalStore(subscribe, () =>
    JSON.stringify(sessions.map((session) => session.sync.snapshot().environment?.machine_name)),
  );

  return useMemo(() => {
    const found = parseMachineNames(names);

    return sessions.map((session, index) =>
      machineLabeled(session, found[index] ?? null, pairings),
    );
  }, [names, sessions, pairings]);
}
