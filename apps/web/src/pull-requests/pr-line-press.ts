import type { HTMLAttributes } from "react";

const HOLD_MS = 450;

/* touch only; a mouse has the plus button */
export function createHold(
  onHold: () => void,
  ms: number,
): { start(pointer: string): void; cancel(): void } {
  let handle: ReturnType<typeof setTimeout> | null = null;

  function cancel(): void {
    if (handle !== null) {
      clearTimeout(handle);
      handle = null;
    }
  }

  return {
    start(pointer) {
      cancel();

      if (pointer === "touch") {
        handle = setTimeout(() => {
          handle = null;
          onHold();
        }, ms);
      }
    },
    cancel,
  };
}

/* one finger at a time, so one timer serves every row */
let current: ReturnType<typeof createHold> | null = null;

export function holdHandlers(pick: () => void): HTMLAttributes<HTMLDivElement> {
  return {
    onPointerDown(event) {
      current?.cancel();
      current = createHold(pick, HOLD_MS);
      current.start(event.pointerType);
    },
    onPointerUp: () => current?.cancel(),
    onPointerCancel: () => current?.cancel(),
    onPointerLeave: () => current?.cancel(),
  };
}
