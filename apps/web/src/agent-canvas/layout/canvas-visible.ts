import type { Frame, TileFrame } from "./canvas-layout.ts";

/* page frames that may run at once */
export const STILL_LIMIT = 24;

/* half a screen each side counts as near */
const NEAR = 0.5;

function around(view: Frame): Frame {
  return {
    x: view.x - view.w * NEAR,
    y: view.y - view.h * NEAR,
    w: view.w * (1 + 2 * NEAR),
    h: view.h * (1 + 2 * NEAR),
  };
}

function meets(a: Frame, b: Frame): boolean {
  return a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
}

function distance(frame: Frame, view: Frame): number {
  return Math.hypot(
    frame.x + frame.w / 2 - (view.x + view.w / 2),
    frame.y + frame.h / 2 - (view.y + view.h / 2),
  );
}

/* paths whose content may load: near ones, pages capped, nearest first */
export function renderPaths(
  tiles: readonly TileFrame[],
  view: Frame,
  limit: number = STILL_LIMIT,
): Set<string> {
  const near = around(view);
  const inside = tiles.filter((tile) => meets(tile.frame, near));
  const pages = inside
    .filter((tile) => tile.item.kind === "page")
    .toSorted((a, b) => distance(a.frame, view) - distance(b.frame, view))
    .slice(0, limit);
  const images = inside.filter((tile) => tile.item.kind === "image");

  return new Set([...pages, ...images].map((tile) => tile.item.path));
}
