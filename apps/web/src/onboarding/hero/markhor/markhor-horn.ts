import { add, scale } from "../hero-vec.ts";
import type { TubeSpec } from "../hero-tube.ts";
import type { Vec3 } from "../iso/iso-types.ts";

export const HORN_SAMPLES = 70;

const REACH = 56;

const BOW = 14;

const HEIGHT = 130;

const TURNS = 3.6;

function axisAt(s: number): { r: number; z: number } {
  return { r: REACH * s - BOW * s * s, z: HEIGHT * s - 8 * s * s };
}

export function hornRadius(s: number): number {
  return 1.7 + 10.2 * (1 - s) ** 0.78;
}

/* one horn in (right, forward, up) space; the other is its mirror */
export function hornLocal(): Vec3[] {
  return Array.from({ length: HORN_SAMPLES }, (_, i) => {
    const s = i / (HORN_SAMPLES - 1);
    const here = axisAt(s);
    const ahead = axisAt(Math.min(1, s + 0.01));
    const tr = ahead.r - here.r;
    const tz = ahead.z - here.z;
    const length = Math.hypot(tr, tz) || 1;
    const spin = 2 * Math.PI * TURNS * s;
    const spiral = 8.4 * (1 - 0.55 * s) * Math.min(1, s / 0.12);

    return [
      here.r - (tz / length) * spiral * Math.sin(spin),
      spiral * Math.cos(spin),
      here.z + (tr / length) * spiral * Math.sin(spin),
    ];
  });
}

export function hornSpec(
  frame: { right: Vec3; forward: Vec3; base: Vec3 },
  side: 1 | -1,
): TubeSpec {
  const centres = hornLocal().map(([r, f, z]) =>
    add(frame.base, add(scale(frame.right, side * r), add(scale(frame.forward, f), [0, 0, z]))),
  );

  return {
    centres,
    radii: centres.map((_, i) => hornRadius(i / (HORN_SAMPLES - 1))),
    ridges: [
      { phase: 0.5, twist: 2 * Math.PI * TURNS * side },
      { phase: 0.5 + Math.PI, twist: 2 * Math.PI * TURNS * side },
    ],
  };
}
