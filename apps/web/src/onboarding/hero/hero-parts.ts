import { circleNode, dotsNode, lineNode, pathNode, toneNode, type HeroNode } from "./hero-node.ts";
import { circleRing } from "./iso/iso-plan.ts";
import { fitProjection, iso, pathOf } from "./iso/iso-projection.ts";
import { onTop, ring } from "./iso/iso-strokes.ts";
import type { Projection, Vec2, Vec3 } from "./iso/iso-types.ts";

export type Rig = { P: Projection; at(point: Vec3): Vec2 };

export function rigOf(
  points: readonly Vec3[],
  view: { w: number; h: number },
  azimuth: number,
  pad: number,
): Rig {
  const P = fitProjection(points, view.w, view.h, { pad, azimuth });

  return { P, at: (point) => iso(point, P) };
}

export type Disc = { cx: number; cy: number; r: number; z: number };

export function discPath(disc: Disc, P: Projection, steps = 48): string {
  return onTop(circleRing(disc.cx, disc.cy, disc.r, steps), disc.z, P, true);
}

export function discNode(disc: Disc, tone: number, P: Projection): HeroNode {
  return toneNode(discPath(disc, P), tone);
}

/* flat ring between two radii, drawn with an even-odd fill */
export function annulusNode(disc: Disc, inner: number, tone: number, P: Projection): HeroNode {
  const d = discPath(disc, P) + discPath({ ...disc, r: inner }, P);

  return pathNode(d, "hero-tone", { "data-t": tone, fillRule: "evenodd" });
}

/* radial marks on a flat disc; every nth is longer */
export function radialTicks(
  disc: Disc,
  span: { from: number; to: number; long: number },
  count: number,
  every: number,
  P: Projection,
): { minor: string; major: string } {
  const minor: string[] = [];
  const major: string[] = [];

  for (let i = 0; i < count; i++) {
    const a = (i / count) * Math.PI * 2;
    const big = i % every === 0;
    const end = big ? span.long : span.to;
    const from = iso(
      [disc.cx + span.from * Math.cos(a), disc.cy + span.from * Math.sin(a), disc.z],
      P,
    );
    const to = iso([disc.cx + end * Math.cos(a), disc.cy + end * Math.sin(a), disc.z], P);

    (big ? major : minor).push(pathOf([from, to]));
  }

  return { minor: minor.join(""), major: major.join("") };
}

/* slotted screw head seen from above */
export function screwNodes(at: Vec2, z: number, angle: number, P: Projection): HeroNode[] {
  const slot = (sign: number): Vec3 => [
    at[0] + sign * 1.3 * Math.cos(angle),
    at[1] + sign * 1.3 * Math.sin(angle),
    z,
  ];

  return [
    pathNode(onTop(circleRing(at[0], at[1], 1.9, 14), z, P, true), "hero-tone", { "data-t": 3 }),
    lineNode(ring({ cx: at[0], cy: at[1], radius: 1.9 }, z, P, 14), "lo"),
    lineNode(pathOf([iso(slot(-1), P), iso(slot(1), P)]), "hi"),
  ];
}

export function haloNode(path: string): HeroNode {
  return pathNode(path, "hero-halo");
}

export function boltDots(disc: Disc, count: number, P: Projection): HeroNode {
  const points = Array.from({ length: count }, (_, i) => {
    const a = (i / count) * Math.PI * 2;

    return iso([disc.cx + disc.r * Math.cos(a), disc.cy + disc.r * Math.sin(a), disc.z], P);
  });

  return dotsNode(points, 0.7, "hi");
}

export function lamp(at: Vec2, r: number, className: string): HeroNode {
  return circleNode(at, r, className);
}
