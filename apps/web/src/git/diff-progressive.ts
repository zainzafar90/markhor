import { useCallback, useEffect, useState } from "react";

export function nextCount(current: number, total: number, step: number): number {
  return Math.min(current + step, total);
}

export function revealedCount(current: number, total: number, index: number): number {
  return Math.max(current, Math.min(index + 1, total));
}

/* mount in slices, not all at once */
export function useProgressiveCount(
  total: number,
  step: number,
): { count: number; revealThrough(index: number): void } {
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

  const revealThrough = useCallback(
    (index: number) =>
      setState((held) => ({
        total,
        count: revealedCount(held.total === total ? held.count : first, total, index),
      })),
    [total, first],
  );

  return { count: current, revealThrough };
}
