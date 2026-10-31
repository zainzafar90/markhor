import { useEffect, useRef, type RefObject } from "react";

import { easeInOut, RIDGE_HEIGHT, RIDGE_WIDTH, ridgeY } from "./onboarding-ridge-model.ts";

const CLIMB_MS = 1100;

function percent(part: number, whole: number): string {
  return `${(part / whole) * 100}%`;
}

/* walks the climber along the ridge; rests on target */
export function useRidgeClimb(root: RefObject<HTMLElement | null>, target: number): void {
  const at = useRef(0);

  useEffect(() => {
    const element = root.current;

    if (!element) {
      return;
    }

    const paint = (x: number): void => {
      at.current = x;
      element.style.setProperty("--climb-x", percent(x, RIDGE_WIDTH));
      element.style.setProperty("--climb-y", percent(ridgeY(x), RIDGE_HEIGHT));
    };

    if (matchMedia("(prefers-reduced-motion: reduce)").matches) {
      paint(target);
      return;
    }

    const from = at.current;
    const start = performance.now();
    let frame = 0;

    const tick = (now: number): void => {
      const done = Math.min(1, (now - start) / CLIMB_MS);

      paint(from + (target - from) * easeInOut(done));

      if (done < 1) {
        frame = requestAnimationFrame(tick);
      }
    };

    frame = requestAnimationFrame(tick);

    return () => cancelAnimationFrame(frame);
  }, [root, target]);
}
