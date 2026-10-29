import type { KeyboardEvent } from "react";

const FOCUSABLE = "input, [role=option]";
const STEPS: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 };

/* arrows walk the search box and options */
export function arrowFocus(event: KeyboardEvent<HTMLElement>): void {
  const step = STEPS[event.key];

  if (step === undefined) {
    return;
  }

  const stops = Array.from(event.currentTarget.querySelectorAll<HTMLElement>(FOCUSABLE));
  const at = stops.indexOf(document.activeElement as HTMLElement);
  const next = stops[Math.min(Math.max(at + step, 0), stops.length - 1)];

  event.preventDefault();
  next?.focus();
}
