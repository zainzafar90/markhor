import type { CanvasItem } from "./layout/canvas-items.ts";

/* reading order: name, kind, turn */
export function tileLabel(item: CanvasItem, title: string, gone: boolean): string {
  const parts = [title, item.kind === "page" ? "page" : "image", `turn ${Math.max(item.turn, 1)}`];

  if (gone) {
    parts.push("not available");
  }

  return parts.join(", ");
}

export function rowLabel(turn: number, label: string): string {
  return `Turn ${Math.max(turn, 1)}: ${label}`;
}

export const CANVAS_HELP =
  "Drag to pan. Scroll to pan, Control or Command with scroll or pinch to zoom. " +
  "Arrow keys pan, plus and minus zoom, zero fits all.";

export function zoomText(scale: number): string {
  return `${Math.round(scale * 100)}%`;
}
