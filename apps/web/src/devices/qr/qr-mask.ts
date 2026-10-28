import { at } from "./qr-at.ts";
import { isDark, isFixed, setCell, type Grid } from "./qr-grid.ts";

const MASKS: readonly ((x: number, y: number) => boolean)[] = [
  (x, y) => (x + y) % 2 === 0,
  (_x, y) => y % 2 === 0,
  (x) => x % 3 === 0,
  (x, y) => (x + y) % 3 === 0,
  (x, y) => (Math.floor(x / 3) + Math.floor(y / 2)) % 2 === 0,
  (x, y) => ((x * y) % 2) + ((x * y) % 3) === 0,
  (x, y) => (((x * y) % 2) + ((x * y) % 3)) % 2 === 0,
  (x, y) => (((x + y) % 2) + ((x * y) % 3)) % 2 === 0,
];

export const MASK_COUNT = MASKS.length;

export function applyMask(grid: Grid, mask: number): void {
  const flips = at(MASKS, mask);

  for (let y = 0; y < grid.size; y += 1) {
    for (let x = 0; x < grid.size; x += 1) {
      if (!isFixed(grid, x, y) && flips(x, y)) {
        setCell(grid, x, y, !isDark(grid, x, y), false);
      }
    }
  }
}

/* 3 + (run - 5) for each run of five or more in one line */
function runPenalty(line: readonly boolean[]): number {
  let total = 0;
  let run = 1;

  for (let index = 1; index <= line.length; index += 1) {
    if (index < line.length && at(line, index) === at(line, index - 1)) {
      run += 1;
      continue;
    }

    total += run >= 5 ? run - 2 : 0;
    run = 1;
  }

  return total;
}

const FINDER_LIKE = [true, false, true, true, true, false, true];

/* the 1:1:3:1:1 pattern with four light modules on either side */
function finderPenalty(line: readonly boolean[]): number {
  let total = 0;

  for (let start = 0; start + FINDER_LIKE.length <= line.length; start += 1) {
    const core = FINDER_LIKE.every((dark, offset) => at(line, start + offset) === dark);
    const light = (from: number): boolean =>
      from >= 0 && from + 4 <= line.length && line.slice(from, from + 4).every((dark) => !dark);

    if (core && (light(start - 4) || light(start + FINDER_LIKE.length))) {
      total += 40;
    }
  }

  return total;
}

function blockPenalty(grid: Grid): number {
  let total = 0;

  for (let y = 0; y + 1 < grid.size; y += 1) {
    for (let x = 0; x + 1 < grid.size; x += 1) {
      const colour = isDark(grid, x, y);

      if (
        isDark(grid, x + 1, y) === colour &&
        isDark(grid, x, y + 1) === colour &&
        isDark(grid, x + 1, y + 1) === colour
      ) {
        total += 3;
      }
    }
  }

  return total;
}

function balancePenalty(grid: Grid): number {
  const dark = grid.dark.flat().filter(Boolean).length;
  const percent = (dark * 100) / (grid.size * grid.size);

  return Math.floor(Math.abs(percent - 50) / 5) * 10;
}

/* lower is easier for a camera to read */
export function penalty(grid: Grid): number {
  const rows = grid.dark;
  const columns = rows.map((_row, x) => rows.map((row) => at(row, x)));
  const lines = [...rows, ...columns];

  return (
    lines.reduce((sum, line) => sum + runPenalty(line) + finderPenalty(line), 0) +
    blockPenalty(grid) +
    balancePenalty(grid)
  );
}
