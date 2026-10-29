import type { FieldClear, FieldPool, FieldSpec } from "./field-frame.ts";

/* where the field lives: welcome and done fill the window, the dock only whispers */
export type FieldVariant = "welcome" | "done" | "dock";

/* hue indexes: accent, working blue, Claude, Codex */
export const HUE_ROLES = ["--accent-tint", "--tone-blue", "--tone-orange", "--text-muted"] as const;

/* pixels of the page per cell: the canvas runs at one eighth */
export const CELL = 8;

type Layout = {
  /* the board each shape was drawn on */
  board: { w: number; h: number };
  base: number;
  alpha: number;
  pools: readonly FieldPool[];
  clears: readonly FieldClear[];
};

const LAYOUTS: Record<FieldVariant, Layout> = {
  welcome: {
    board: { w: 1440, h: 900 },
    base: 0.07,
    alpha: 1,
    pools: [
      { x: 720, y: 290, r: 260, hue: 0, a: 0.32 },
      { x: 540, y: 220, r: 520, hue: 1, a: 0.2 },
      { x: 960, y: 520, r: 560, hue: 0, a: 0.14 },
    ],
    clears: [
      { x: 720, y: 600, rx: 430, ry: 150, k: 0.95, p: 2 },
      { x: 720, y: 290, rx: 120, ry: 90, k: 0.6, p: 2 },
    ],
  },
  done: {
    board: { w: 1094, h: 884 },
    base: 0.07,
    alpha: 1,
    pools: [
      { x: 120, y: 820, r: 460, hue: 2, a: 0.42 },
      { x: 1060, y: 760, r: 420, hue: 3, a: 0.32 },
      { x: 547, y: 200, r: 300, hue: 0, a: 0.18 },
    ],
    clears: [
      { x: 547, y: 600, rx: 420, ry: 220, k: 0.95 },
      { x: 547, y: 200, rx: 300, ry: 110, k: 0.7, p: 2 },
    ],
  },
  dock: {
    board: { w: 820, h: 218 },
    base: 0.03,
    alpha: 0.7,
    pools: [
      { x: 150, y: 70, r: 230, hue: 2, a: 0.34 },
      { x: 330, y: 40, r: 200, hue: 3, a: 0.24 },
    ],
    clears: [{ x: 410, y: 130, rx: 320, ry: 60, k: 0.8 }],
  },
};

/* the board's shapes scaled to the real size, laid on a grid of cells */
export function fieldSpec(variant: FieldVariant, width: number, height: number): FieldSpec {
  const layout = LAYOUTS[variant];
  const sx = width / layout.board.w;
  const sy = height / layout.board.h;

  return {
    cols: Math.max(1, Math.ceil(width / CELL)),
    rows: Math.max(1, Math.ceil(height / CELL)),
    cell: CELL,
    base: layout.base,
    alpha: layout.alpha,
    pools: layout.pools.map((pool) => ({
      ...pool,
      x: pool.x * sx,
      y: pool.y * sy,
      r: pool.r * sx,
    })),
    clears: layout.clears.map((clear) => ({
      ...clear,
      x: clear.x * sx,
      y: clear.y * sy,
      rx: clear.rx * sx,
      ry: clear.ry * sy,
    })),
  };
}
