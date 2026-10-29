import { group, lineNode, rampNode, toneNode, type HeroNode } from "./hero-node.ts";
import { edgeLines, ridgeLines } from "./hero-tube-lines.ts";
import { add, cross, dot, onRing, scale, sub, turnBetween, unit } from "./hero-vec.ts";
import { iso, pathOf } from "./iso/iso-projection.ts";
import { convexHull } from "./iso/iso-ring-math.ts";
import type { Projection, Vec2, Vec3 } from "./iso/iso-types.ts";
import { lightOf, viewOf } from "./iso/iso-view.ts";

export type Ridge = { phase: number; twist: number };

export type TubeSpec = {
  centres: readonly Vec3[];
  radii: readonly number[];
  ridges: readonly Ridge[];
};

export type Chunk = { depth: number; node: HeroNode; hull: string };

export type Ring = { c: Vec3; u: Vec3; v: Vec3; t: Vec3; r: number; view: number; lit: number };

const SIDES = 14;

const HALF_PI = Math.PI / 2;

const LEVELS = 12;

/* lit-band half-widths from where light grazes to where it is full */
const BANDS: readonly (readonly [number, number])[] = Array.from({ length: LEVELS }, (_, k) => [
  Math.acos(-0.15 + (1.07 * (k + 1)) / (LEVELS + 1)),
  k + 1,
]);

function framesOf(spec: TubeSpec, P: Projection): Ring[] {
  const view = viewOf(P);
  const light = lightOf(P);
  const last = spec.centres.length - 1;
  let u: Vec3 = [1, 0, 0];

  return spec.centres.map((c, i) => {
    const next = spec.centres[Math.min(last, i + 1)] ?? c;
    const prev = spec.centres[Math.max(0, i - 1)] ?? c;
    const t = unit(sub(next, prev));

    u = unit(sub(u, scale(t, dot(u, t))));

    const v = cross(t, u);

    return {
      c,
      u,
      v,
      t,
      r: spec.radii[i] ?? 1,
      view: Math.atan2(dot(view, v), dot(view, u)),
      lit: Math.atan2(dot(light, v), dot(light, u)),
    };
  });
}

function ringPoints(ring: Ring, from: number, to: number, steps: number, P: Projection): Vec2[] {
  return Array.from({ length: steps + 1 }, (_, k) =>
    iso(onRing(ring.c, ring.u, ring.v, ring.r, from + ((to - from) * k) / steps), P),
  );
}

function limits(ring: Ring, half: number): readonly [number, number] {
  const offset = turnBetween(ring.lit, ring.view);

  return [Math.max(offset - half, -HALF_PI), Math.min(offset + half, HALF_PI)];
}

function bandPath(a: Ring, b: Ring, half: number, P: Projection): string | null {
  const [lowA, highA] = limits(a, half);
  const [lowB, highB] = limits(b, half);

  if (highA - lowA < 0.05 || highB - lowB < 0.05) {
    return null;
  }

  const near = ringPoints(a, a.view + lowA, a.view + highA, 6, P);
  const far = ringPoints(b, b.view + lowB, b.view + highB, 6, P).toReversed();

  return pathOf([...near, ...far], true);
}

function extended(a: Ring, b: Ring, by: number): Ring {
  return {
    ...b,
    c: add(b.c, scale(sub(b.c, a.c), by)),
    r: b.r + (b.r - a.r) * by,
  };
}

function chunkOf(
  rings: readonly [Ring | null, Ring, Ring],
  s: readonly [number, number],
  spec: TubeSpec,
  P: Projection,
): Chunk {
  const [, a, past] = rings;
  const b = extended(a, past, 0.45);
  const hullPoints = [
    ...ringPoints(a, 0, Math.PI * 2, SIDES, P),
    ...ringPoints(b, 0, Math.PI * 2, SIDES, P),
  ];
  const hull = pathOf(convexHull(hullPoints), true);
  const bands = BANDS.flatMap(([half, tone]) => {
    const d = bandPath(a, b, half, P);

    return d === null ? [] : [rampNode(d, tone)];
  });
  const ridges = ridgeLines(a, past, spec.ridges, s, P);
  const { lit, shade } = edgeLines([rings[0], a, b], P);
  const mid = scale([a.c[0] + b.c[0], a.c[1] + b.c[1], a.c[2] + b.c[2]], 0.5);

  return {
    depth: dot(viewOf(P), mid),
    hull,
    node: group({ className: "hero-chunk" }, [
      rampNode(hull, 0),
      ...bands,
      toneNode(ridges.groove, 0),
      pathLit(ridges.lit),
      lineNode(shade, "hi"),
      lineNode(lit, "hi"),
    ]),
  };
}

function pathLit(d: string): HeroNode {
  return { tag: "path", attrs: { className: "hero-line hero-glint-line", d } };
}

function capOf(ring: Ring, depth: number, P: Projection): Chunk {
  const d = pathOf(ringPoints(ring, 0, Math.PI * 2, SIDES, P), true);

  return {
    depth,
    hull: d,
    node: group({ className: "hero-chunk" }, [rampNode(d, LEVELS), lineNode(d, "hi")]),
  };
}

export function tubeChunks(spec: TubeSpec, P: Projection): Chunk[] {
  const rings = framesOf(spec, P);
  const last = rings.length - 1;
  const tip = rings[last];
  const chunks = tubeLinks(rings, last, spec, P);

  return tip === undefined ? chunks : [...chunks, capOf(tip, dot(viewOf(P), tip.c) + 0.5, P)];
}

function tubeLinks(rings: readonly Ring[], last: number, spec: TubeSpec, P: Projection): Chunk[] {
  return rings.slice(0, -1).flatMap((ring, i) => {
    const next = rings[i + 1];

    return next === undefined
      ? []
      : [chunkOf([rings[i - 1] ?? null, ring, next], [i / last, (i + 1) / last], spec, P)];
  });
}
