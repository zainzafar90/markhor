import { add, scale } from "../hero-vec.ts";
import type { Section } from "../hero-ribbon.ts";
import type { Vec3 } from "../iso/iso-types.ts";

export const HORN_SAMPLES = 96;

const LEAN = (26 * Math.PI) / 180;

const LENGTH = 116;

const BOW = 7;

const TURNS = 2.75;

const WIDE = 12.6;

const THIN = 0.5;

const TIP = 0.7;

export function widthAt(s: number): number {
  return TIP + (WIDE - TIP) * (1 - s) ** 0.6;
}

/* one horn: a straight axis leaning out, with a flat lens twisting down it */
export function hornSections(frame: { right: Vec3; base: Vec3 }, side: 1 | -1): Section[] {
  return Array.from({ length: HORN_SAMPLES }, (_, i) => {
    const s = i / (HORN_SAMPLES - 1);
    const along = LENGTH * s;
    const out = Math.sin(LEAN) * along + BOW * s * s;
    const up = Math.cos(LEAN) * along;
    const wide = widthAt(s);

    return {
      c: add(frame.base, add(scale(frame.right, side * out), [0, 0, up])),
      wide,
      deep: wide * THIN,
      twist: side * 2 * Math.PI * TURNS * s,
    };
  });
}
