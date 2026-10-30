import type { GoatSlot } from "./field-goat.ts";
import { CELL } from "./field-spec.ts";

/* offsets ignore the rise transform that rects would include */
function offsetWithin(node: HTMLElement, root: HTMLElement): { x: number; y: number } {
  let x = 0;
  let y = 0;
  let at: HTMLElement | null = node;

  while (at !== null && at !== root) {
    x += at.offsetLeft;
    y += at.offsetTop;
    at = at.offsetParent instanceof HTMLElement ? at.offsetParent : null;
  }

  return { x, y };
}

export function slotCells(slot: HTMLElement | null, root: HTMLElement): GoatSlot | null {
  if (slot === null) {
    return null;
  }

  const at = offsetWithin(slot, root);

  return {
    col: Math.round(at.x / CELL),
    row: Math.round(at.y / CELL),
    cols: Math.floor(slot.offsetWidth / CELL),
    rows: Math.floor(slot.offsetHeight / CELL),
  };
}
