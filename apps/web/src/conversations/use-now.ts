import { useSyncExternalStore } from "react";

import { createNowClock, type NowClock } from "./now-clock.ts";

const clocks = new Map<number, NowClock>();

function browserClock(intervalMs: number): NowClock {
  return createNowClock(intervalMs, {
    now: Date.now,
    every(run, ms) {
      const timer = window.setInterval(run, ms);

      return () => window.clearInterval(timer);
    },
    visible: () => document.visibilityState === "visible",
    onShown(run) {
      const onChange = (): void => {
        if (document.visibilityState === "visible") {
          run();
        }
      };

      document.addEventListener("visibilitychange", onChange);

      return () => document.removeEventListener("visibilitychange", onChange);
    },
  });
}

/* one shared timer per interval, however many views read it */
export function useNow(intervalMs = 60_000): number {
  let clock = clocks.get(intervalMs);

  if (clock === undefined) {
    clock = browserClock(intervalMs);
    clocks.set(intervalMs, clock);
  }

  return useSyncExternalStore(clock.subscribe, clock.get);
}
