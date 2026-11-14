import { useEffect } from "react";

import type { AppSession } from "../app/app-session.ts";
import { createForegroundProbe } from "./foreground-probe.ts";

/* a bfcache restore never saw the hide */
const UNKNOWN_HIDDEN_MS = Number.POSITIVE_INFINITY;

function probeFor(session: AppSession): (hiddenMs: number) => void {
  return createForegroundProbe({
    session,
    online: () => globalThis.navigator?.onLine ?? true,
    now: () => Date.now(),
    later: (run, ms) => void setTimeout(run, ms),
  });
}

/* tab or phone browser returns: check the stream now, not at 45 s */
export function useForegroundProbe(started: ReadonlySet<AppSession>): void {
  useEffect(() => {
    const probes = new Map<AppSession, (hiddenMs: number) => void>();
    let hiddenAt: number | null = null;

    const run = (hiddenMs: number): void => {
      for (const session of started) {
        const probe = probes.get(session) ?? probeFor(session);

        probes.set(session, probe);
        probe(hiddenMs);
      }
    };
    const onVisibility = (): void => {
      if (document.visibilityState === "hidden") {
        hiddenAt = Date.now();
        return;
      }

      run(hiddenAt === null ? 0 : Date.now() - hiddenAt);
      hiddenAt = null;
    };
    const onShow = (event: PageTransitionEvent): void => {
      run(event.persisted ? UNKNOWN_HIDDEN_MS : 0);
    };
    const onOnline = (): void => run(0);

    document.addEventListener("visibilitychange", onVisibility);
    window.addEventListener("pageshow", onShow);
    window.addEventListener("online", onOnline);

    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      window.removeEventListener("pageshow", onShow);
      window.removeEventListener("online", onOnline);
    };
  }, [started]);
}
