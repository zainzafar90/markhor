import type { FieldClear, FieldPool, FieldSpec } from "./field-frame.ts";
import { GOAT, placeGoat, type GoatPlacement, type GoatSlot } from "./field-goat.ts";

export type FieldVariant = "welcome" | "done";

export const HUE_ROLES = ["--accent-tint", "--tone-blue", "--tone-orange", "--text-muted"] as const;

export const CELL = 8;

type Layout = {
  board: { w: number; h: number };
  base: number;
  alpha: number;
  pools: readonly FieldPool[];
  clears: readonly FieldClear[];
};

const LAYOUTS: Record<FieldVariant, Layout> = {
  welcome: {
    board: { w: 1440, h: 900 },
    base: 0.035,
    alpha: 0.85,
    pools: [
      { x: 720, y: 290, r: 260, hue: 0, a: 0.16 },
      { x: 540, y: 220, r: 520, hue: 1, a: 0.1 },
      { x: 960, y: 520, r: 560, hue: 0, a: 0.07 },
    ],
    clears: [
      { x: 720, y: 600, rx: 430, ry: 150, k: 0.95, p: 2 },
    ],
  },
  done: {
    board: { w: 1094, h: 884 },
    base: 0.035,
    alpha: 0.55,
    pools: [
      { x: 120, y: 820, r: 460, hue: 2, a: 0.2 },
      { x: 1060, y: 760, r: 420, hue: 3, a: 0.16 },
      { x: 547, y: 200, r: 300, hue: 0, a: 0.09 },
    ],
    clears: [
      { x: 547, y: 600, rx: 420, ry: 220, k: 0.95 },
      { x: 547, y: 200, rx: 300, ry: 110, k: 0.7, p: 2 },
    ],
  },
};

const GOAT_CLEAR_REACH = 0.62;

const GOAT_CLEAR_K = 0.85;

function goatClear(goat: GoatPlacement): FieldClear {
  return {
    x: (goat.col + goat.cols / 2) * CELL,
    y: (goat.row + goat.rows / 2) * CELL,
    rx: goat.cols * CELL * GOAT_CLEAR_REACH,
    ry: goat.rows * CELL * GOAT_CLEAR_REACH,
    k: GOAT_CLEAR_K,
    p: 2,
  };
}

export function fieldSpec(
  variant: FieldVariant,
  width: number,
  height: number,
  slot: GoatSlot | null = null,
): FieldSpec {
  const goat = variant === "welcome" && slot !== null ? placeGoat(GOAT, slot) : null;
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
    clears: [
      ...layout.clears.map((clear) => ({
        ...clear,
        x: clear.x * sx,
        y: clear.y * sy,
        rx: clear.rx * sx,
        ry: clear.ry * sy,
      })),
      ...(goat ? [goatClear(goat)] : []),
    ],
    goat,
  };
}
