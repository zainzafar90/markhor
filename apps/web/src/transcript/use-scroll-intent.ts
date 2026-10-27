import {
  useMemo,
  useRef,
  type KeyboardEvent,
  type PointerEvent,
  type TouchEvent,
  type WheelEvent,
} from "react";

const UP_KEYS = new Set(["ArrowUp", "PageUp", "Home"]);

export type ScrollIntent = {
  onWheel(event: WheelEvent<HTMLDivElement>): void;
  onTouchStart(event: TouchEvent<HTMLDivElement>): void;
  onTouchMove(event: TouchEvent<HTMLDivElement>): void;
  onKeyDown(event: KeyboardEvent<HTMLDivElement>): void;
  onPointerDown(event: PointerEvent<HTMLDivElement>): void;
};

/* input fires before scroll, so a follow write can't win */
export function useScrollIntent(unstick: () => void, press: () => void): ScrollIntent {
  const touchY = useRef<number | null>(null);

  return useMemo(
    () => ({
      onWheel(event) {
        if (event.deltaY < 0) {
          unstick();
        }
      },
      onTouchStart(event) {
        touchY.current = event.touches[0]?.clientY ?? null;
      },
      onTouchMove(event) {
        const y = event.touches[0]?.clientY;

        if (touchY.current !== null && y !== undefined && y > touchY.current) {
          unstick();
        }

        touchY.current = y ?? null;
      },
      onKeyDown(event) {
        if (UP_KEYS.has(event.key)) {
          unstick();
        }
      },
      onPointerDown(event) {
        if (event.target === event.currentTarget) {
          press();
        }
      },
    }),
    [press, unstick],
  );
}
