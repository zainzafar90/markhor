import { useEffect, useState } from "react";

/* false for the first paint, so a state that starts true still animates in */
export function useArmed(): boolean {
  const [armed, setArmed] = useState(false);

  useEffect(() => {
    const frame = requestAnimationFrame(() => setArmed(true));

    return () => cancelAnimationFrame(frame);
  }, []);

  return armed;
}
