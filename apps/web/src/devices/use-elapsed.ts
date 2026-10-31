import { useEffect, useState } from "react";

/* monotonic timer, so clock changes cannot move it */
export function useElapsedMs(intervalMs: number): number {
  const [elapsed, setElapsed] = useState(0);

  useEffect(() => {
    const start = performance.now();
    const timer = window.setInterval(() => setElapsed(performance.now() - start), intervalMs);

    return () => window.clearInterval(timer);
  }, [intervalMs]);

  return elapsed;
}
