import { circleRing } from "./iso-plan.ts";
import { iso, pathOf } from "./iso-projection.ts";
import type { Projection, Vec2, Vec3 } from "./iso-types.ts";

export function onTop(points: readonly Vec2[], z: number, projection: Projection, closed = false) {
  return pathOf(
    points.map(([x, y]) => iso([x, y, z], projection)),
    closed,
  );
}

export function segment(from: Vec3, to: Vec3, projection: Projection): string {
  return pathOf([iso(from, projection), iso(to, projection)]);
}

export function ring(
  at: { cx: number; cy: number; radius: number },
  z: number,
  projection: Projection,
  steps = 40,
): string {
  return onTop(circleRing(at.cx, at.cy, at.radius, steps), z, projection, true);
}
