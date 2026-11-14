import { useRef, type PointerEvent } from "react";

import { swipeStep } from "./lightbox-fit.ts";

type Start = { x: number; y: number };

/* touch only; mouse drags are left alone */
export function useLightboxSwipe(onStep: (by: 1 | -1) => void): {
  onPointerDown(event: PointerEvent): void;
  onPointerUp(event: PointerEvent): void;
  onPointerCancel(): void;
} {
  const start = useRef<Start | null>(null);

  return {
    onPointerDown(event) {
      start.current = event.pointerType === "touch" ? { x: event.clientX, y: event.clientY } : null;
    },
    onPointerUp(event) {
      const from = start.current;

      start.current = null;

      if (from === null) {
        return;
      }

      const by = swipeStep(event.clientX - from.x, event.clientY - from.y);

      if (by !== 0) {
        onStep(by);
      }
    },
    onPointerCancel() {
      start.current = null;
    },
  };
}
