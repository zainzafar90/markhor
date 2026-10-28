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

export function createLineDrag(): {
  start(pointerId: number, row: object, pick: () => void): void;
  finish(pointerId: number, row: object, pick: () => void): void;
  cancel(): void;
} {
  let anchor: { pointerId: number; row: object; pick(): void } | null = null;

  return {
    start(pointerId, row, pick) {
      anchor = { pointerId, row, pick };
    },
    finish(pointerId, row, pick) {
      if (anchor === null || anchor.pointerId !== pointerId) {
        return;
      }

      const started = anchor;

      anchor = null;
      started.pick();

      if (started.row !== row) {
        pick();
      }
    },
    cancel() {
      anchor = null;
    },
  };
}

const drag = createLineDrag();

export function holdHandlers(pick: () => void, start: () => void): HTMLAttributes<HTMLDivElement> {
  return {
    onPointerDown(event) {
      current?.cancel();
      drag.cancel();

      if (event.target instanceof Element && event.target.closest("button, a, textarea")) {
        return;
      }

      if (event.pointerType === "mouse") {
        if (
          event.button !== 0 ||
          !(event.target instanceof Element) ||
          !event.target.closest(".diff-no, .diff-comment-cell")
        ) {
          return;
        }

        event.preventDefault();
        drag.start(event.pointerId, event.currentTarget, start);

        return;
      }

      current = createHold(pick, HOLD_MS);
      current.start(event.pointerType);
    },
    onPointerUp(event) {
      current?.cancel();
      drag.finish(event.pointerId, event.currentTarget, pick);
    },
    onPointerCancel() {
      current?.cancel();
      drag.cancel();
    },
    onPointerLeave: () => current?.cancel(),
  };
}
