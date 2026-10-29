import { group, lineNode, rampNode, type HeroNode } from "./hero-node.ts";
import { add, cross, dot, scale, sub, unit } from "./hero-vec.ts";
import { iso, pathOf } from "./iso/iso-projection.ts";
import { convexHull } from "./iso/iso-ring-math.ts";
import type { Projection, Vec2, Vec3 } from "./iso/iso-types.ts";
import { lightOf, viewOf } from "./iso/iso-view.ts";

/* a lens-shaped section turned about the axis by twist */
export type Section = { c: Vec3; wide: number; deep: number; twist: number };

export type Chunk = { depth: number; node: HeroNode; hull: string };

export const LEVELS = 12;

const SIDES = 24;

const RIDGE_EVERY = 6;

type Frame = { u: Vec3; v: Vec3 };

/* sharp keel at both ends of the long axis */
export function lensPoint(theta: number, wide: number, deep: number, twist: number): Vec2 {
  const x = wide * Math.cos(theta);
  const y = deep * Math.sin(theta) * Math.abs(Math.sin(theta));

  return [x * Math.cos(twist) - y * Math.sin(twist), x * Math.sin(twist) + y * Math.cos(twist)];
}

function framesOf(sections: readonly Section[]): Frame[] {
  const last = sections.length - 1;
  let u: Vec3 = [1, 0, 0];

  return sections.map((section, i) => {
    const next = sections[Math.min(last, i + 1)]?.c ?? section.c;
    const prev = sections[Math.max(0, i - 1)]?.c ?? section.c;
    const t = unit(sub(next, prev));

    u = unit(sub(u, scale(t, dot(u, t))));

    return { u, v: cross(t, u) };
  });
}

function ringOf(section: Section, frame: Frame): Vec3[] {
  return Array.from({ length: SIDES }, (_, k) => {
    const [x, y] = lensPoint((k / SIDES) * Math.PI * 2, section.wide, section.deep, section.twist);

    return add(section.c, add(scale(frame.u, x), scale(frame.v, y)));
  });
}

export function levelOf(lambert: number, ridge: boolean): number {
  const lit = Math.min(1, Math.max(0, (lambert + 0.45) / 1.35)) ** 1.25;
  const level = Math.round(LEVELS * lit);

  return ridge ? Math.max(0, level - 3) : level;
}

function facesOf(
  near: readonly Vec3[],
  far: readonly Vec3[],
  centre: Vec3,
  ridge: boolean,
  P: Projection,
): HeroNode[] {
  const view = viewOf(P);
  const light = lightOf(P);

  return near.flatMap((a, k) => {
    const b = near[(k + 1) % SIDES] ?? a;
    const d = far[k] ?? a;
    const e = far[(k + 1) % SIDES] ?? b;
    const raw = unit(cross(sub(b, a), sub(d, a)));
    const mid = scale(add(add(a, b), add(d, e)), 0.25);
    const normal = dot(raw, sub(mid, centre)) < 0 ? scale(raw, -1) : raw;

    if (dot(normal, view) < 0.02) {
      return [];
    }

    const quad = [a, b, e, d].map((point) => iso(point, P));

    return [rampNode(pathOf(quad, true), levelOf(dot(normal, light), ridge))];
  });
}

function extremes(points: readonly Vec2[]): readonly [Vec2, Vec2] {
  const ordered = points.toSorted((p, q) => p[0] - q[0]);

  return [ordered[0] ?? [0, 0], ordered[ordered.length - 1] ?? [0, 0]];
}

export function ribbonChunks(sections: readonly Section[], P: Projection): Chunk[] {
  const frames = framesOf(sections);
  const rings = sections.map((section, i) =>
    ringOf(section, frames[i] ?? { u: [1, 0, 0], v: [0, 1, 0] }),
  );
  const flat = rings.map((ring) => ring.map((point) => iso(point, P)));

  return rings.slice(0, -1).flatMap((ring, i) => {
    const far = rings[i + 1];
    const section = sections[i];
    const here = flat[i];
    const there = flat[i + 1];

    if (far === undefined || section === undefined || here === undefined || there === undefined) {
      return [];
    }

    const [left, right] = extremes(here);
    const [nextLeft, nextRight] = extremes(there);
    const edges = pathOf([left, nextLeft]) + pathOf([right, nextRight]);
    const mid = scale(add(section.c, sections[i + 1]?.c ?? section.c), 0.5);

    return [
      {
        depth: dot(viewOf(P), mid),
        hull: pathOf(convexHull([...here, ...there]), true),
        node: group({ className: "hero-chunk" }, [
          ...facesOf(ring, far, section.c, i % RIDGE_EVERY === 0, P),
          lineNode(edges, "lo"),
        ]),
      },
    ];
  });
}
