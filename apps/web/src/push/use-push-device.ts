import { useEffect } from "react";

import { browserPushSupport } from "./push-support.ts";

/* keeps this device's push subscription and presence current */
export function usePushDevice(enabled: boolean): void {
  useEffect(() => {
    if (!enabled || browserPushSupport() !== "ready") {
      return;
    }

    let stop: (() => void) | null = null;
    let cancelled = false;

    import("./runner/push-device-runner.ts")
      .then((runner) => {
        stop = cancelled ? null : runner.startPushDevice();
      })
      .catch((error: unknown) => console.warn("markhor: push did not load", error));

    return () => {
      cancelled = true;
      stop?.();
    };
  }, [enabled]);
}
