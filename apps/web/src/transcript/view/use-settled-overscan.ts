import { useEffect, useState } from "react";

/* few rows on switch; rest after paint */
const FIRST_OVERSCAN = 2;
const SETTLED_OVERSCAN = 6;
const SETTLE_DELAY_MS = 150;

export function useSettledOverscan(): number {
  const [settled, setSettled] = useState(false);

  useEffect(() => {
    const timer = setTimeout(() => setSettled(true), SETTLE_DELAY_MS);

    return () => clearTimeout(timer);
  }, []);

  return settled ? SETTLED_OVERSCAN : FIRST_OVERSCAN;
}
