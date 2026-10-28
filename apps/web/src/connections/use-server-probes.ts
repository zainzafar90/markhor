import { useEffect, useMemo, useState } from "react";

import { startProbing, type ProbeState, type ProbeTarget } from "./server-probe.ts";

const POLL_MS = 20_000;

const browserTimers = {
  setInterval: (run: () => void, ms: number) => window.setInterval(run, ms),
  clearInterval: (handle: number) => window.clearInterval(handle),
};

function onShown(run: () => void): () => void {
  const listener = (): void => {
    if (document.visibilityState === "visible") {
      run();
    }
  };

  document.addEventListener("visibilitychange", listener);
  return () => document.removeEventListener("visibilitychange", listener);
}

type Held = { api: ProbeTarget["api"]; state: ProbeState };

export function useServerProbes(targets: readonly ProbeTarget[]): ReadonlyMap<string, ProbeState> {
  const [held, setHeld] = useState<ReadonlyMap<string, Held>>(new Map());

  useEffect(
    () =>
      startProbing({
        targets,
        intervalMs: POLL_MS,
        timers: browserTimers,
        visible: () => document.visibilityState === "visible",
        onShown,
        onState: (key, state) => {
          const api = targets.find((target) => target.key === key)?.api;

          if (api) {
            setHeld((now) => new Map(now).set(key, { api, state }));
          }
        },
      }),
    [targets],
  );

  /* hides results from an earlier connection */
  return useMemo(
    () =>
      new Map(
        targets.flatMap((target) => {
          const each = held.get(target.key);

          return each?.api === target.api ? [[target.key, each.state] as const] : [];
        }),
      ),
    [held, targets],
  );
}
