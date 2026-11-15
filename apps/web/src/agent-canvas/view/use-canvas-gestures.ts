import { useEffect, useRef, type KeyboardEvent, type PointerEvent, type RefObject } from "react";

import { keyIntent, wheelIntent, type Intent } from "./canvas-input.ts";
import type { Pinch, Point } from "./canvas-zoom.ts";
import type { ViewApi } from "./use-canvas-view.ts";

/* shorter moves are clicks */
const DRAG_SLOP = 4;

function apply(api: ViewApi, intent: Intent, at: Point): void {
  if (intent.kind === "pan") {
    api.pan(intent.dx, intent.dy);
  } else if (intent.kind === "zoom") {
    api.zoomAt(intent.factor, at);
  } else if (intent.kind === "step") {
    api.step(intent.direction);
  } else {
    api.fit();
  }
}

function pinchOf(points: Iterable<Point>): Pinch | null {
  const [a, b] = [...points];

  if (a === undefined || b === undefined) {
    return null;
  }

  return {
    center: { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 },
    distance: Math.hypot(a.x - b.x, a.y - b.y),
  };
}

function local(event: PointerEvent<HTMLElement>): Point {
  const box = event.currentTarget.getBoundingClientRect();

  return { x: event.clientX - box.left, y: event.clientY - box.top };
}

type Gestures = {
  onPointerDown(event: PointerEvent<HTMLElement>): void;
  onPointerMove(event: PointerEvent<HTMLElement>): void;
  onPointerEnd(event: PointerEvent<HTMLElement>): void;
  onClickCapture(event: { preventDefault(): void; stopPropagation(): void }): void;
  onKeyDown(event: KeyboardEvent<HTMLElement>): void;
};

/* wheel is native: React's own listener is passive */
export function useCanvasGestures(ref: RefObject<HTMLElement | null>, api: ViewApi): Gestures {
  const latest = useRef(api);
  const pointers = useRef(new Map<number, Point>());
  const drag = useRef({ origin: { x: 0, y: 0 }, moved: false, swallow: false });

  useEffect(() => {
    latest.current = api;
  });

  useEffect(() => {
    const element = ref.current;

    if (element === null) {
      return undefined;
    }

    const onWheel = (event: WheelEvent): void => {
      const box = element.getBoundingClientRect();

      event.preventDefault();
      apply(latest.current, wheelIntent(event), {
        x: event.clientX - box.left,
        y: event.clientY - box.top,
      });
    };

    element.addEventListener("wheel", onWheel, { passive: false });

    return () => element.removeEventListener("wheel", onWheel);
  }, [ref]);

  return {
    onPointerDown: (event) => {
      if (event.pointerType === "mouse" && event.button !== 0) {
        return;
      }

      const at = local(event);

      pointers.current.set(event.pointerId, at);
      drag.current = { origin: at, moved: false, swallow: false };
    },
    onPointerMove: (event) => {
      const before = pointers.current.get(event.pointerId);

      if (before === undefined) {
        return;
      }

      const at = local(event);
      const pair = pinchOf(pointers.current.values());

      pointers.current.set(event.pointerId, at);

      if (pair !== null) {
        const next = pinchOf(pointers.current.values());

        drag.current.moved = true;

        if (next !== null) {
          latest.current.pinch(pair, next);
        }

        return;
      }

      const far = Math.hypot(at.x - drag.current.origin.x, at.y - drag.current.origin.y);

      if (!drag.current.moved && far < DRAG_SLOP) {
        return;
      }

      if (!drag.current.moved) {
        event.currentTarget.setPointerCapture(event.pointerId);
      }

      drag.current.moved = true;
      latest.current.pan(at.x - before.x, at.y - before.y);
    },
    onPointerEnd: (event) => {
      if (pointers.current.delete(event.pointerId)) {
        drag.current.swallow = drag.current.moved;
      }
    },
    onClickCapture: (event) => {
      if (drag.current.swallow) {
        drag.current.swallow = false;
        event.preventDefault();
        event.stopPropagation();
      }
    },
    onKeyDown: (event) => {
      const intent = event.ctrlKey || event.metaKey || event.altKey ? null : keyIntent(event.key);
      const box = event.currentTarget.getBoundingClientRect();

      if (intent !== null) {
        event.preventDefault();
        apply(latest.current, intent, { x: box.width / 2, y: box.height / 2 });
      }
    },
  };
}
