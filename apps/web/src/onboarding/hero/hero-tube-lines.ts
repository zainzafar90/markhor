import { onRing, turnBetween, unit, cross } from "./hero-vec.ts";
import { iso, pathOf } from "./iso/iso-projection.ts";
import type { Projection, Vec2 } from "./iso/iso-types.ts";
import { viewOf } from "./iso/iso-view.ts";
import type { Ridge, Ring } from "./hero-tube.ts";

export function edgeOf(ring: Ring, P: Projection, side: number): Vec2 {
  const s = unit(cross(ring.t, viewOf(P)));

  return iso(onRing(ring.c, s, ring.v, ring.r * side, 0), P);
}

const GROOVE = 0.11;

export function ridgeLines(
  a: Ring,
  b: Ring,
  ridges: readonly Ridge[],
  s: readonly [number, number],
  P: Projection,
) {
  const groove: string[] = [];
  const lit: string[] = [];

  for (const ridge of ridges) {
    const angles = [ridge.phase + ridge.twist * s[0], ridge.phase + ridge.twist * s[1]] as const;
    const seen = [a, b].every((ring, k) => Math.abs(turnBetween(angles[k] ?? 0, ring.view)) < 1.35);

    if (!seen) {
      continue;
    }

    const at = (ring: Ring, k: number, bump: number): Vec2 =>
      iso(onRing(ring.c, ring.u, ring.v, ring.r * 1.03, (angles[k] ?? 0) + bump), P);

    groove.push(
      pathOf([at(a, 0, -GROOVE), at(a, 0, GROOVE), at(b, 1, GROOVE), at(b, 1, -GROOVE)], true),
    );
    lit.push(pathOf([at(a, 0, GROOVE * 1.7), at(b, 1, GROOVE * 1.7)]));
  }

  return { groove: groove.join(""), lit: lit.join("") };
}

export function edgeLines(rings: readonly [Ring | null, Ring, Ring], P: Projection) {
  const [prev, a, b] = rings;
  const side = (ring: Ring, k: number): Vec2 => edgeOf(ring, P, k);
  const left = side(a, 1)[0] + side(b, 1)[0] < side(a, -1)[0] + side(b, -1)[0] ? 1 : -1;
  const trace = (k: number): string => {
    const from = side(a, k);
    const stub = prev === null ? from : lerp(side(prev, k), from, 0.6);

    return pathOf([stub, from, side(b, k)]);
  };

  return { lit: trace(left), shade: trace(-left) };
}

function lerp(a: Vec2, b: Vec2, k: number): Vec2 {
  return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
}

/* pushes ring b past itself so neighbouring chunks overlap */
