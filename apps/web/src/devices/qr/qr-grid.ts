import { at } from "./qr-at.ts";
import { formatBits, versionBits } from "./qr-info-bits.ts";
import { sizeOf, specFor } from "./qr-spec.ts";

/* fixed: a function module the data and mask never touch */
export type Grid = { size: number; dark: boolean[][]; fixed: boolean[][] };

function matrix(size: number): boolean[][] {
  return Array.from({ length: size }, () => Array.from({ length: size }, () => false));
}

export function newGrid(version: number): Grid {
  const size = sizeOf(version);

  return { size, dark: matrix(size), fixed: matrix(size) };
}

export function isDark(grid: Grid, x: number, y: number): boolean {
  return at(at(grid.dark, y), x);
}

export function isFixed(grid: Grid, x: number, y: number): boolean {
  return at(at(grid.fixed, y), x);
}

export function setCell(grid: Grid, x: number, y: number, dark: boolean, fixed: boolean): void {
  if (x < 0 || y < 0 || x >= grid.size || y >= grid.size) {
    return;
  }

  at(grid.dark, y)[x] = dark;
  at(grid.fixed, y)[x] = fixed;
}

function finder(grid: Grid, cx: number, cy: number): void {
  for (let dy = -4; dy <= 4; dy += 1) {
    for (let dx = -4; dx <= 4; dx += 1) {
      const ring = Math.max(Math.abs(dx), Math.abs(dy));

      setCell(grid, cx + dx, cy + dy, ring !== 2 && ring !== 4, true);
    }
  }
}

function alignment(grid: Grid, cx: number, cy: number): void {
  for (let dy = -2; dy <= 2; dy += 1) {
    for (let dx = -2; dx <= 2; dx += 1) {
      setCell(grid, cx + dx, cy + dy, Math.max(Math.abs(dx), Math.abs(dy)) !== 1, true);
    }
  }
}

function alignments(grid: Grid, version: number): void {
  const centres = specFor(version).alignment;
  const last = centres.length - 1;

  centres.forEach((cy, row) => {
    centres.forEach((cx, column) => {
      const onFinder =
        (row === 0 && (column === 0 || column === last)) || (row === last && column === 0);

      if (!onFinder) {
        alignment(grid, cx, cy);
      }
    });
  });
}

function versionInfo(grid: Grid, version: number): void {
  if (version < 7) {
    return;
  }

  const bits = versionBits(version);

  for (let index = 0; index < 18; index += 1) {
    const dark = ((bits >> index) & 1) === 1;
    const a = grid.size - 11 + (index % 3);
    const b = Math.floor(index / 3);

    setCell(grid, a, b, dark, true);
    setCell(grid, b, a, dark, true);
  }
}

/* timing lines, finders, alignment and version info */
export function drawFunctionPatterns(grid: Grid, version: number): void {
  for (let index = 0; index < grid.size; index += 1) {
    setCell(grid, 6, index, index % 2 === 0, true);
    setCell(grid, index, 6, index % 2 === 0, true);
  }

  finder(grid, 3, 3);
  finder(grid, grid.size - 4, 3);
  finder(grid, 3, grid.size - 4);
  alignments(grid, version);
  versionInfo(grid, version);
  drawFormat(grid, 0);
}

/* both copies, plus the one module that is always dark */
export function drawFormat(grid: Grid, mask: number): void {
  const bits = formatBits(mask);
  const bit = (index: number): boolean => ((bits >> index) & 1) === 1;
  const { size } = grid;

  for (let index = 0; index <= 5; index += 1) {
    setCell(grid, 8, index, bit(index), true);
  }

  setCell(grid, 8, 7, bit(6), true);
  setCell(grid, 8, 8, bit(7), true);
  setCell(grid, 7, 8, bit(8), true);

  for (let index = 9; index < 15; index += 1) {
    setCell(grid, 14 - index, 8, bit(index), true);
  }

  for (let index = 0; index < 8; index += 1) {
    setCell(grid, size - 1 - index, 8, bit(index), true);
  }

  for (let index = 8; index < 15; index += 1) {
    setCell(grid, 8, size - 15 + index, bit(index), true);
  }

  setCell(grid, 8, size - 8, true, true);
}

/* data bits snake up and down two-column strips from the right */
export function placeData(grid: Grid, words: readonly number[]): void {
  const total = words.length * 8;
  let index = 0;

  for (let right = grid.size - 1; right >= 1; right -= 2) {
    const strip = right === 6 ? 5 : right;

    for (let step = 0; step < grid.size; step += 1) {
      for (let offset = 0; offset < 2; offset += 1) {
        const x = strip - offset;
        const upward = ((strip + 1) & 2) === 0;
        const y = upward ? grid.size - 1 - step : step;

        if (!isFixed(grid, x, y) && index < total) {
          setCell(grid, x, y, ((at(words, index >> 3) >> (7 - (index & 7))) & 1) === 1, false);
          index += 1;
        }
      }
    }

    if (right === 6) {
      right -= 1;
    }
  }
}
