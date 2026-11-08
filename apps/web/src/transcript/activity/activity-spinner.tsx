import { memo, useEffect, useRef, type ReactElement } from "react";

import { useReducedMotion } from "../../ui/use-reduced-motion.ts";

const FRAMES = [..."⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"];
const FRAME_MS = 80;

/* writes frame as text; no render per frame */
export const ActivitySpinner = memo(function ActivitySpinner(): ReactElement {
  const node = useRef<HTMLSpanElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    if (reduced) {
      return;
    }

    const span = node.current;
    let frame = 0;
    const timer = window.setInterval(() => {
      frame = (frame + 1) % FRAMES.length;

      if (span) {
        span.textContent = FRAMES[frame] ?? "";
      }
    }, FRAME_MS);

    return () => {
      window.clearInterval(timer);

      if (span) {
        span.textContent = FRAMES[0] ?? "";
      }
    };
  }, [reduced]);

  return (
    <span className="run-spinner" ref={node} aria-hidden="true">
      {FRAMES[0]}
    </span>
  );
});
