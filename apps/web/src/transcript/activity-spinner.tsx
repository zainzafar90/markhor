import { memo, useEffect, useRef, type ReactElement } from "react";

const FRAMES = [..."⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"];
const FRAME_MS = 80;

function reducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/* writes the frame as text; no render per frame */
export const ActivitySpinner = memo(function ActivitySpinner(): ReactElement {
  const node = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    if (reducedMotion()) {
      return;
    }

    let frame = 0;
    const timer = window.setInterval(() => {
      frame = (frame + 1) % FRAMES.length;

      if (node.current) {
        node.current.textContent = FRAMES[frame] ?? "";
      }
    }, FRAME_MS);

    return () => window.clearInterval(timer);
  }, []);

  return (
    <span className="run-spinner" ref={node} aria-hidden="true">
      {FRAMES[0]}
    </span>
  );
});
