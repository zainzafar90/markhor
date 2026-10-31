import { extrude } from "./iso-extrude.ts";
import { circleRing, roundedPlan } from "./iso-plan.ts";
import type { Plan, Projection, SolidPaths } from "./iso-types.ts";

export function slabOf(
  plan: Plan,
  z: number,
  height: number,
  projection: Projection,
  steps = 8,
  bevel = 0,
): SolidPaths {
  return extrude(roundedPlan(plan, steps), z, height, projection, { convex: true, bevel });
}

export function cylinder(
  at: { cx: number; cy: number; radius: number },
  z: number,
  height: number,
  projection: Projection,
  steps = 32,
  bevel = 0,
): SolidPaths {
  const ring = circleRing(at.cx, at.cy, at.radius, steps);

  return extrude(ring, z, height, projection, { convex: true, bevel });
}

export function haloOf(plan: Plan, z: number, height: number, projection: Projection): string {
  return slabOf(plan, z, height, projection).fill;
}
