import type { KeyboardEvent, WheelEvent } from "react";

import { isRovingKey, rovingIndex } from "../ui/roving-keys.ts";

const LINE_PX = 16;

/* one tab stop; arrows, Home and End move between marks */
export function moveMarkFocus(event: KeyboardEvent<HTMLElement>): void {
  if (!isRovingKey(event.key)) {
    return;
  }

  const marks = [...event.currentTarget.querySelectorAll<HTMLButtonElement>(".timeline-mark")];
  const current = marks.findIndex((mark) => mark === document.activeElement);
  const next = rovingIndex(
    event.key,
    current,
    marks.map(() => false),
  );

  if (next >= 0) {
    event.preventDefault();
    marks[next]?.focus();
  }
}

/* the strip sits beside the scroller; its wheel scrolls the chat */
export function forwardWheel(event: WheelEvent<HTMLElement>, viewport: HTMLElement | null): void {
  if (viewport === null || event.ctrlKey) {
    return;
  }

  viewport.scrollBy({ top: event.deltaY * wheelUnit(event.deltaMode, viewport.clientHeight) });
}

/* deltaMode: 0 pixels, 1 lines, 2 pages */
function wheelUnit(mode: number, pagePx: number): number {
  if (mode === 1) {
    return LINE_PX;
  }

  return mode === 2 ? pagePx : 1;
}
