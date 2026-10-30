import { goatBrightness, goatLevel, type GoatPlacement } from "./field-goat.ts";
import { glareGain, NO_LIGHTS, pointerGain, type Lights } from "./field-light.ts";

export type FieldPool = { x: number; y: number; r: number; hue: number; a: number };

export type FieldClear = { x: number; y: number; rx: number; ry: number; k: number; p?: number };

export type FieldSpec = {
  cols: number;
  rows: number;
  cell: number;
  base: number;
  alpha: number;
  pools: readonly FieldPool[];
  clears: readonly FieldClear[];
  goat: GoatPlacement | null;
};

export type FieldFrame = {
  step: Uint8Array;
  hue: Uint8Array;
};

export const STEPS = 6;

const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

function hash(i: number, j: number, seed: number): number {
  let h = (i * 374761393 + j * 668265263 + seed * 2147483647) | 0;

  h = Math.imul(h ^ (h >>> 13), 1274126177);

  return ((h ^ (h >>> 16)) >>> 0) / 4294967295;
}

function smooth(t: number): number {
  return t * t * (3 - 2 * t);
}

function noise(x: number, y: number, seed: number): number {
  const i = Math.floor(x);
  const j = Math.floor(y);
  const fx = smooth(x - i);
  const fy = smooth(y - j);
  const a = hash(i, j, seed);
  const b = hash(i + 1, j, seed);
  const c = hash(i, j + 1, seed);
  const d = hash(i + 1, j + 1, seed);

  return a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy;
}

export function ditherOn(level: number, col: number, row: number): boolean {
  const threshold = ((BAYER[(row % 4) * 4 + (col % 4)] ?? 0) + 0.5) / 16;

  return level > threshold * 0.8;
}

export function poolAt(pool: FieldPool, index: number, t: number): { x: number; y: number } {
  return {
    x: pool.x + Math.sin(t * 0.35 + index) * 28,
    y: pool.y + Math.cos(t * 0.27 + index) * 18,
  };
}

function strongest(spec: FieldSpec, x: number, y: number, t: number): { v: number; hue: number } {
  let v = 0;
  let best = 0;
  let hue = spec.pools[0]?.hue ?? 0;

  spec.pools.forEach((pool, index) => {
    const at = poolAt(pool, index, t);
    const g = pool.a * Math.exp(-((x - at.x) ** 2 + (y - at.y) ** 2) / (pool.r * pool.r));

    v += g;

    if (g > best) {
      best = g;
      hue = pool.hue;
    }
  });

  return { v, hue };
}

function cleared(spec: FieldSpec, x: number, y: number, v: number): number {
  let out = v;

  for (const clear of spec.clears) {
    const q = ((x - clear.x) / clear.rx) ** 2 + ((y - clear.y) / clear.ry) ** 2;

    out *= 1 - clear.k * Math.exp(-(q ** (clear.p ?? 1)));
  }

  return out;
}

export function cellLevel(
  spec: FieldSpec,
  col: number,
  row: number,
  t: number,
  lights: Lights = NO_LIGHTS,
): { level: number; hue: number } {
  const x = (col + 0.5) * spec.cell;
  const y = (row + 0.5) * spec.cell;
  const { v, hue } = strongest(spec, x, y, t);
  const lit = pointerGain(lights.pointer, x, y);
  const grain = 0.7 + 0.6 * noise(x / 70 + t * 0.15, y / 70, 7);
  const sheen = glareGain(lights.glare, x, y);
  const art = goatLevel(spec.goat, col, row);

  if (art > 0) {
    const bright = goatBrightness(art, x, y, t, lit, sheen);

    return { level: Math.min(1, cleared(spec, x, y, v) + bright), hue: 0 };
  }

  const level = Math.min(1, cleared(spec, x, y, (v + spec.base + lit) * grain + sheen * (0.5 + v * 4)));

  return { level, hue: lit > v ? 0 : hue };
}

export function buildFrame(spec: FieldSpec, t: number, lights: Lights = NO_LIGHTS): FieldFrame {
  const size = spec.cols * spec.rows;
  const step = new Uint8Array(size);
  const hue = new Uint8Array(size);

  for (let row = 0; row < spec.rows; row++) {
    for (let col = 0; col < spec.cols; col++) {
      const cell = cellLevel(spec, col, row, t, lights);
      const at = row * spec.cols + col;

      hue[at] = cell.hue;
      step[at] = ditherOn(cell.level, col, row) ? Math.max(1, Math.ceil(cell.level * STEPS)) : 0;
    }
  }

  return { step, hue };
}
