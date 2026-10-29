import { useEffect, useState } from "react";

/* false on first paint, so state animates */
export function useArmed(): boolean {
  const [armed, setArmed] = useState(false);

  useEffect(() => {
    const frame = requestAnimationFrame(() => setArmed(true));

    return () => cancelAnimationFrame(frame);
  }, []);

  return armed;
}
