import {
  useMemo,
  useRef,
  type KeyboardEvent,
  type PointerEvent,
  type TouchEvent,
  type WheelEvent,
} from "react";

const UP_KEYS = new Set(["ArrowUp", "PageUp", "Home"]);

export type KeyIntent = "unstick" | "hold" | null;

/* Tab's focus scroll lands after keydown; Shift+Space pages up */
export function keyIntent(key: string, shiftKey: boolean): KeyIntent {
  if (UP_KEYS.has(key) || (key === " " && shiftKey)) {
    return "unstick";
  }

  return key === "Tab" ? "hold" : null;
}

export type ScrollIntent = {
  onWheel(event: WheelEvent<HTMLDivElement>): void;
  onTouchStart(event: TouchEvent<HTMLDivElement>): void;
  onTouchMove(event: TouchEvent<HTMLDivElement>): void;
  onKeyDown(event: KeyboardEvent<HTMLDivElement>): void;
  onPointerDown(event: PointerEvent<HTMLDivElement>): void;
};

/* input precedes scroll; follow write can't win */
export function useScrollIntent(unstick: () => void,
  press: () => void,
  hold: (kind: "pointer" | "key") => void,
): ScrollIntent {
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
        const intent = keyIntent(event.key, event.shiftKey);

        if (intent === "unstick") {
          unstick();
        } else if (intent === "hold") {
          hold("key");
        }
      },
      onPointerDown(event) {
        if (event.target === event.currentTarget) {
          press();
        } else {
          hold("pointer");
        }
      },
    }),
    [hold, press, unstick],
  );
}
