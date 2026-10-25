import { useEffect, useState } from "react";

/* ms now, refreshed while the caller is mounted */
export function useClock(everyMs: number): number {
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), everyMs);

    return () => window.clearInterval(timer);
  }, [everyMs]);

  return now;
}
