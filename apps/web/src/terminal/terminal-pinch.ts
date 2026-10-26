import { pinchFont } from "./terminal-size.ts";

function distance(touches: TouchList): number {
  const [a, b] = [touches.item(0), touches.item(1)];

  return a && b ? Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY) : 0;
}

/* two fingers resize the font; the caller saves the final size */
export function watchPinch(
  host: HTMLElement,
  current: () => number,
  apply: (size: number) => void,
  commit: (size: number) => void,
): () => void {
  let start: { distance: number; font: number } | null = null;
  let latest = current();

  const onStart = (event: TouchEvent): void => {
    if (event.touches.length === 2) {
      start = { distance: distance(event.touches), font: current() };
    }
  };
  const onMove = (event: TouchEvent): void => {
    if (start === null || event.touches.length !== 2) {
      return;
    }

    event.preventDefault();
    latest = pinchFont(start.font, start.distance, distance(event.touches));
    apply(latest);
  };
  const onEnd = (): void => {
    if (start !== null) {
      start = null;
      commit(latest);
    }
  };

  host.addEventListener("touchstart", onStart, { passive: true });
  host.addEventListener("touchmove", onMove, { passive: false });
  host.addEventListener("touchend", onEnd);
  host.addEventListener("touchcancel", onEnd);

  return () => {
    host.removeEventListener("touchstart", onStart);
    host.removeEventListener("touchmove", onMove);
    host.removeEventListener("touchend", onEnd);
    host.removeEventListener("touchcancel", onEnd);
  };
}
