import { MAX_COLS, MAX_ROWS } from "../contract/workspace/terminal-contract.ts";

export const MIN_FONT = 9;
export const MAX_FONT = 24;
export const DEFAULT_FONT = 13;

const FONT_KEY = "markhor.terminal.font";
const MIN_COLS = 2;
const MIN_ROWS = 1;

export type FontStorage = {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
};

export function clampFont(size: number): number {
  return Math.min(MAX_FONT, Math.max(MIN_FONT, Math.round(size)));
}

export function pinchFont(startSize: number, startDistance: number, distance: number): number {
  return clampFont((startSize * distance) / startDistance);
}

/* null: storage blocked or nothing saved */
export function loadFont(storage: FontStorage | null): number {
  const saved = Number(storage?.getItem(FONT_KEY));

  return Number.isFinite(saved) && saved > 0 ? clampFont(saved) : DEFAULT_FONT;
}

export function saveFont(storage: FontStorage | null, size: number): void {
  storage?.setItem(FONT_KEY, String(clampFont(size)));
}

export type Metrics = { width: number; height: number; cellWidth: number; cellHeight: number };

/* null until measured; hidden panes keep size */
export function fitSize(metrics: Metrics): { cols: number; rows: number } | null {
  if (
    metrics.cellWidth <= 0 ||
    metrics.cellHeight <= 0 ||
    metrics.width <= 0 ||
    metrics.height <= 0
  ) {
    return null;
  }

  const cols = Math.floor(metrics.width / metrics.cellWidth);
  const rows = Math.floor(metrics.height / metrics.cellHeight);

  return {
    cols: Math.min(MAX_COLS, Math.max(MIN_COLS, cols)),
    rows: Math.min(MAX_ROWS, Math.max(MIN_ROWS, rows)),
  };
}
