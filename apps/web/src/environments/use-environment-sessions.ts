import { useEffect, useMemo, useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { EnvironmentSpec } from "./environment-spec.ts";

/* one session per spec object, kept across renders */
export function useEnvironmentSessions(
  specs: readonly EnvironmentSpec[],
  make: (spec: EnvironmentSpec) => AppSession,
  connected: boolean,
): AppSession[] {
  const [cache] = useState(() => new Map<EnvironmentSpec, AppSession>());
  const [started] = useState(() => new Set<AppSession>());

  const sessions = useMemo(
    () =>
      specs.map((spec) => {
        const existing = cache.get(spec);

        if (existing) {
          return existing;
        }

        const session = make(spec);

        cache.set(spec, session);
        return session;
      }),
    [cache, make, specs],
  );

  useEffect(() => {
    for (const [spec, session] of cache) {
      if (!sessions.includes(session)) {
        session.dispose();
        cache.delete(spec);
      }
    }
  }, [cache, sessions]);

  useEffect(() => {
    if (!connected) {
      started.clear();
      return;
    }

    for (const session of sessions) {
      if (!started.has(session)) {
        started.add(session);
        session.outbox.restore();
        session.outbox.resumeUnauthorized();
        void session.sync.connect();
      }
    }
  }, [connected, sessions, started]);

  useEffect(
    () => () => {
      cache.forEach((session) => {
        session.dispose();
        started.delete(session);
      });
    },
    [cache, started],
  );

  return sessions;
}
