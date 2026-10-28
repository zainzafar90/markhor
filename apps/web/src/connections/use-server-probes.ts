import { useEffect, useState } from "react";

import { startProbing, type ProbeState, type ProbeTarget } from "./server-probe.ts";

const POLL_MS = 20_000;

const browserTimers = {
  setInterval: (run: () => void, ms: number) => window.setInterval(run, ms),
  clearInterval: (handle: number) => window.clearInterval(handle),
};

/* polls only while the view using it is mounted */
export function useServerProbes(targets: readonly ProbeTarget[]): ReadonlyMap<string, ProbeState> {
  const [states, setStates] = useState<ReadonlyMap<string, ProbeState>>(new Map());

  useEffect(
    () =>
      startProbing({
        targets,
        intervalMs: POLL_MS,
        timers: browserTimers,
        visible: () => document.visibilityState === "visible",
        onState: (key, state) => setStates((now) => new Map(now).set(key, state)),
      }),
    [targets],
  );

  return states;
}
