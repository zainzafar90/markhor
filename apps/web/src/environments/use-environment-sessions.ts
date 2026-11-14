import { useEffect, useMemo, useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { EnvironmentSpec } from "./environment-spec.ts";
import { useForegroundProbe } from "./foreground/use-foreground-probe.ts";
import { createSessionCache } from "./session-cache.ts";

/* one session per connection, kept across renders */
export function useEnvironmentSessions(
  specs: readonly EnvironmentSpec[],
  make: (spec: EnvironmentSpec) => AppSession,
  connected: boolean,
): AppSession[] {
  const [cache] = useState(createSessionCache);
  const [started] = useState(() => new Set<AppSession>());
  const resolved = useMemo(() => cache.resolve(specs, make), [cache, make, specs]);
  const sessions = useMemo(() => resolved.map((each) => each.view), [resolved]);

  useEffect(() => {
    for (const session of cache.retire(specs)) {
      started.delete(session);
      void session.close();
    }
  }, [cache, specs, started]);

  useEffect(() => {
    if (!connected) {
      started.clear();
      return;
    }

    for (const { base } of resolved) {
      if (!started.has(base)) {
        started.add(base);
        base.staging.revive();
        base.outbox.restore();
        base.outbox.resumeUnauthorized();
        void base.sync.connect();
      }
    }
  }, [connected, resolved, started]);

  useEffect(() => {
    const wake = (): void => started.forEach((session) => session.wake());

    window.addEventListener("online", wake);
    return () => window.removeEventListener("online", wake);
  }, [started]);

  useForegroundProbe(started);

  useEffect(
    () => () => {
      cache.all().forEach((session) => {
        session.dispose();
        started.delete(session);
      });
    },
    [cache, started],
  );

  return sessions;
}
