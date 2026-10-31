import { circleNode, pathNode, toneNode, type HeroNode } from "./hero-node.ts";
import { circleRing } from "./iso/iso-plan.ts";
import { fitProjection, iso } from "./iso/iso-projection.ts";
import { onTop } from "./iso/iso-strokes.ts";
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

export function lamp(at: Vec2, r: number, className: string): HeroNode {
  return circleNode(at, r, className);
}
