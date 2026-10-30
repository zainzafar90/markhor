import { GOAT_ART } from "./field-goat-art.ts";

export type GoatArt = { cols: number; rows: number; levels: Uint8Array };

export type GoatSlot = { col: number; row: number; cols: number; rows: number };

export type GoatPlacement = GoatSlot & { levels: Float32Array };

export const MAX_LEVEL = 15;

const FLOOR = 0.12;

const PULSE = 0.15;

const POINTER_GAIN = 1.2;

export function parseGoat(art: readonly string[]): GoatArt {
  const cols = art[0]?.length ?? 0;

  if (cols === 0) {
    throw new Error("goat art has no rows");
  }

  const levels = new Uint8Array(cols * art.length);

  art.forEach((line, row) => {
    if (line.length !== cols) {
      throw new Error(`goat art row ${row} has ${line.length} cells, expected ${cols}`);
    }

    for (let col = 0; col < cols; col++) {
      const level = Number.parseInt(line.charAt(col), 16);

      if (Number.isNaN(level)) {
        throw new Error(`goat art row ${row} has a bad cell at ${col}`);
      }

      levels[row * cols + col] = level;
    }
  });

  return { cols, rows: art.length, levels };
}

export const GOAT: GoatArt = parseGoat(GOAT_ART);

/* mean and peak of the lit art cells under one grid cell */
function sampleSpan(art: GoatArt, c0: number, c1: number, r0: number, r1: number): number {
  let sum = 0;
  let peak = 0;
  let lit = 0;
  let count = 0;

  for (let row = r0; row < r1; row++) {
    for (let col = c0; col < c1; col++) {
      const level = art.levels[row * art.cols + col] ?? 0;

      count++;

      if (level > 0) {
        sum += level;
        peak = Math.max(peak, level);
        lit++;
      }
    }
  }

  return lit * 2 >= count ? Math.round((sum / lit + peak) / 2) : 0;
}

function span(index: number, scale: number, limit: number): [number, number] {
  const from = Math.min(limit - 1, Math.floor(index / scale));
  const to = Math.min(limit, Math.max(from + 1, Math.ceil((index + 1) / scale)));

  return [from, to];
}

/* fits the art inside the slot, centred, in whole cells */
export function placeGoat(art: GoatArt, slot: GoatSlot): GoatPlacement | null {
  const scale = Math.min(slot.cols / art.cols, slot.rows / art.rows);
  const cols = Math.floor(art.cols * scale);
  const rows = Math.floor(art.rows * scale);

  if (cols < 1 || rows < 1) {
    return null;
  }

  const levels = new Float32Array(cols * rows);

  for (let row = 0; row < rows; row++) {
    for (let col = 0; col < cols; col++) {
      const [c0, c1] = span(col, scale, art.cols);
      const [r0, r1] = span(row, scale, art.rows);

      levels[row * cols + col] = sampleSpan(art, c0, c1, r0, r1) / MAX_LEVEL;
    }
  }

  return {
    col: slot.col + Math.floor((slot.cols - cols) / 2),
    row: slot.row + Math.floor((slot.rows - rows) / 2),
    cols,
    rows,
    levels,
  };
}

export function goatLevel(goat: GoatPlacement | null, col: number, row: number): number {
  if (goat === null) {
    return 0;
  }

  const c = col - goat.col;
  const r = row - goat.row;

  return c < 0 || r < 0 || c >= goat.cols || r >= goat.rows ? 0 : (goat.levels[r * goat.cols + c] ?? 0);
}

/* slow drift across the facets; the outline stays bright and still */
export function goatBrightness(
  level: number,
  x: number,
  y: number,
  t: number,
  lit: number,
  sheen: number,
): number {
  const life = 1 + PULSE * Math.sin(t * 0.8 + (x * 0.6 + y) / 70);

  return (FLOOR + (1 - FLOOR) * level) * life + lit * POINTER_GAIN + sheen * (0.5 + level * 2);
}
