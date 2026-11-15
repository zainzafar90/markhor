import type { CanvasItem } from "./canvas-items.ts";

export type Frame = { x: number; y: number; w: number; h: number };

export type TileFrame = { item: CanvasItem; frame: Frame };

export type Row = {
  turn: number;
  label: string;
  /* top of the row in board pixels */
  y: number;
  tiles: TileFrame[];
};

export type Layout = { rows: Row[]; width: number; height: number };

/* 16:10, as the card still */
export const TILE_W = 320;
export const TILE_H = 200;
export const GAP = 24;
export const PAD = 32;
export const LABEL_H = 32;
export const CAPTION_H = 28;
const ROW_H = LABEL_H + TILE_H + CAPTION_H;
const ROW_GAP = 24;

function labelOf(turn: number, from: string | null): string {
  return from ?? `Turn ${Math.max(turn, 1)}`;
}

function groupByTurn(items: readonly CanvasItem[]): CanvasItem[][] {
  const groups: CanvasItem[][] = [];

  for (const item of items) {
    const last = groups.at(-1);

    if (last !== undefined && last[0]?.turn === item.turn) {
      last.push(item);
    } else {
      groups.push([item]);
    }
  }

  return groups;
}

function rowOf(group: readonly CanvasItem[], index: number): Row {
  const first = group[0];
  const y = PAD + index * (ROW_H + ROW_GAP);
  const tiles = group.map((item, at) => ({
    item,
    frame: { x: PAD + at * (TILE_W + GAP), y: y + LABEL_H, w: TILE_W, h: TILE_H },
  }));

  return {
    turn: first?.turn ?? 0,
    label: labelOf(first?.turn ?? 0, first?.from ?? null),
    y,
    tiles,
  };
}

/* items arrive in place order; sizes never depend on content */
export function layoutCanvas(items: readonly CanvasItem[]): Layout {
  const rows = groupByTurn(items).map(rowOf);
  const widest = Math.max(0, ...rows.map((row) => row.tiles.length));

  return {
    rows,
    width: widest === 0 ? 0 : 2 * PAD + widest * TILE_W + (widest - 1) * GAP,
    height: rows.length === 0 ? 0 : 2 * PAD + rows.length * ROW_H + (rows.length - 1) * ROW_GAP,
  };
}

export function tilesOf(layout: Layout): TileFrame[] {
  return layout.rows.flatMap((row) => row.tiles);
}
