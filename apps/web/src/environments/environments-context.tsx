import { createContext, useContext, useMemo, useSyncExternalStore } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { Pairing } from "./environment-pairing.ts";
import { environmentStatus, type EnvStatus } from "./environment-status.ts";

export type PairingResult = { kind: "saved" } | { kind: "failed"; reason: string };

/* extra addresses; same token for all */
export type RouteControls = {
  /* resolves to a problem, or null when saved */
  add(url: string, text: string): string | null;
  remove(url: string, route: string): PairingResult;
  move(url: string, route: string, delta: -1 | 1): PairingResult;
};

export type PairingControls = {
  pairings: readonly Pairing[];
  problem: string | null;
  /* resolves to a problem, or null when paired */
  pair(link: string): Promise<string | null>;
  /* the token goes with the pairing */
  unpair(url: string): PairingResult;
  /* null goes back to the address label */
  rename(url: string, name: string | null): PairingResult;
  setOff(url: string, off: boolean): PairingResult;
  routes: RouteControls;
};

/* the first session serves this page */
export type Environments = {
  sessions: readonly AppSession[];
  unauthorized: ReadonlySet<string>;
  pairing: PairingControls;
};

export const EnvironmentsContext = createContext<Environments | null>(null);

export function useEnvironments(): Environments {
  const environments = useContext(EnvironmentsContext);

  if (!environments) {
    throw new Error("useEnvironments needs an EnvironmentsContext provider");
  }

  return environments;
}

export function sessionFor(environments: Environments, key: string): AppSession | null {
  return environments.sessions.find((session) => session.environment.key === key) ?? null;
}

export function subscribeAll(sessions: readonly AppSession[]) {
  return (listener: () => void): (() => void) => {
    const stops = sessions.map((session) => session.sync.subscribe(listener));

    return () => stops.forEach((stop) => stop());
  };
}

/* a joined string keeps the snapshot stable */
export function useEnvironmentStatuses(): ReadonlyMap<string, EnvStatus> {
  const { sessions, unauthorized } = useEnvironments();
  const subscribe = useMemo(() => subscribeAll(sessions), [sessions]);
  const joined = useSyncExternalStore(subscribe, () =>
    sessions
      .map((session) =>
        environmentStatus(
          session.sync.snapshot().connection,
          unauthorized.has(session.environment.key),
        ),
      )
      .join(" "),
  );

  return useMemo(() => {
    const statuses = joined.split(" ");

    return new Map(
      sessions.map((session, index) => [session.environment.key, parseStatus(statuses[index])]),
    );
  }, [joined, sessions]);
}

function parseStatus(value: string | undefined): EnvStatus {
  switch (value) {
    case "online":
    case "connecting":
    case "offline":
    case "unauthorized": {
      return value;
    }
    default: {
      return "connecting";
    }
  }
}
