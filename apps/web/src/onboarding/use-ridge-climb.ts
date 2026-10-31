import { useEffect, useRef, type RefObject } from "react";

import { prefersReducedMotion } from "../ui/use-reduced-motion.ts";
import { RIDGE_SUMMIT_X } from "./onboarding-ridge-crest.ts";
import { easeInOut, RIDGE_HEIGHT, RIDGE_WIDTH, ridgeY } from "./onboarding-ridge-model.ts";

const CLIMB_MS = 1100;
/* enough to light the whole range from the summit */
const SUMMIT_LIGHT = 34;

function percent(part: number, whole: number): string {
  return `${(part / whole) * 100}%`;
}

function lightAt(x: number): number {
  return (x / RIDGE_WIDTH) * 100 + SUMMIT_LIGHT * (x / RIDGE_SUMMIT_X) ** 6;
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
      element.style.setProperty("--light-x", `${lightAt(x)}%`);
    };

    if (prefersReducedMotion()) {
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
