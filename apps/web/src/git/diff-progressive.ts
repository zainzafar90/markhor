import { useEffect, useState } from "react";

export function nextCount(current: number, total: number, step: number): number {
  return Math.min(current + step, total);
}

/* mount in slices, not all at once */
export function useProgressiveCount(total: number, step: number): number {
  const first = Math.min(step, total);
  const [state, setState] = useState({ total, count: first });
  const current = state.total === total ? state.count : first;

  useEffect(() => {
    if (current >= total) {
      return;
    }

    const frame = requestAnimationFrame(() =>
      setState({ total, count: nextCount(current, total, step) }),
    );

    return () => cancelAnimationFrame(frame);
  }, [current, total, step]);

  return current;
}
