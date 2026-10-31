import { prefersReducedMotion } from "../ui/use-reduced-motion.ts";

export type RevealPoint = { x: number; y: number };

const REVEAL_MS = 620;
const REVEAL_EASE = "cubic-bezier(0.22, 1, 0.36, 1)";

/* far enough to cover the furthest corner */
export function revealRadius(point: RevealPoint, width: number, height: number): number {
  return Math.hypot(Math.max(point.x, width - point.x), Math.max(point.y, height - point.y));
}

/* keyboard click has no pointer; use centre */
export function clickPoint(event: {
  clientX: number;
  clientY: number;
  currentTarget: Element;
}): RevealPoint {
  if (event.clientX !== 0 || event.clientY !== 0) {
    return { x: event.clientX, y: event.clientY };
  }

  return elementPoint(event.currentTarget);
}

function elementPoint(element: Element): RevealPoint {
  const box = element.getBoundingClientRect();

  return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
}

function focusPoint(): RevealPoint {
  const active = document.activeElement;

  return active !== null && active !== document.body
    ? elementPoint(active)
    : { x: window.innerWidth / 2, y: 0 };
}

function grow(point: RevealPoint): void {
  const radius = revealRadius(point, window.innerWidth, window.innerHeight);
  const at = `at ${point.x}px ${point.y}px`;

  document.documentElement.animate(
    { clipPath: [`circle(0 ${at})`, `circle(${radius}px ${at})`] },
    { duration: REVEAL_MS, easing: REVEAL_EASE, pseudoElement: "::view-transition-new(root)" },
  );
}

let running = false;

/* the theme opens outward from the control */
export function revealTheme(change: () => void, at: RevealPoint | null = null): void {
  const root = document.documentElement;

  if (running || typeof document.startViewTransition !== "function" || prefersReducedMotion()) {
    change();
    return;
  }

  running = true;

  const point = at ?? focusPoint();

  root.dataset["themeReveal"] = "";

  const transition = document.startViewTransition(change);

  /* a skipped transition still applied the theme */
  transition.ready.then(
    () => grow(point),
    () => undefined,
  );
  void transition.finished.finally(() => {
    running = false;
    delete root.dataset["themeReveal"];
  });
}
