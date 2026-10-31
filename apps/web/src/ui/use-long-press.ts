import { useRef, type MouseEvent, type PointerEvent } from "react";

const HOLD_MS = 450;
const MOVE_SLOP = 10;

export function movedTooFar(dx: number, dy: number): boolean {
  return Math.hypot(dx, dy) > MOVE_SLOP;
}

/* touch hold opens menu; iOS sends no contextmenu */
export function useLongPress(onHold: () => void) {
  const timer = useRef<number | null>(null);
  const start = useRef({ x: 0, y: 0 });
  const held = useRef(false);

  function clear(): void {
    if (timer.current !== null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
  }

  return {
    onPointerDown(event: PointerEvent): void {
      held.current = false;

      if (event.pointerType !== "touch") {
        return;
      }

      start.current = { x: event.clientX, y: event.clientY };
      clear();
      timer.current = window.setTimeout(() => {
        timer.current = null;
        held.current = true;
        onHold();
      }, HOLD_MS);
    },
    onPointerMove(event: PointerEvent): void {
      if (movedTooFar(event.clientX - start.current.x, event.clientY - start.current.y)) {
        clear();
      }
    },
    onPointerUp: clear,
    onPointerCancel: clear,
    /* lifting after a hold must not take focus */
    onMouseDownCapture(event: MouseEvent): void {
      if (held.current) {
        event.preventDefault();
      }
    },
    onClickCapture(event: MouseEvent): void {
      if (held.current) {
        held.current = false;
        event.preventDefault();
        event.stopPropagation();
      }
    },
  };
}
