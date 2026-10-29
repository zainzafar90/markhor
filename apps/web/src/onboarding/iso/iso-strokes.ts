import { circleRing, roundedPlan } from "./iso-plan.ts";
import { iso, pathOf, towardViewer } from "./iso-projection.ts";
import { runsOf, signedArea } from "./iso-ring-math.ts";
import type { Plan, Projection, Vec2, Vec3 } from "./iso-types.ts";

export function onTop(points: readonly Vec2[], z: number, projection: Projection, closed = false) {
  return pathOf(
    points.map(([x, y]) => iso([x, y, z], projection)),
    closed,
  );
}

export function planOutline(plan: Plan, z: number, projection: Projection, steps = 8): string {
  return onTop(roundedPlan(plan, steps), z, projection, true);
}

export function lineOnTop(from: Vec2, to: Vec2, z: number, projection: Projection): string {
  return onTop([from, to], z, projection);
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

export function knurl(
  at: { cx: number; cy: number; radius: number },
  span: { z0: number; z1: number },
  count: number,
  projection: Projection,
  inset = 0.4,
): string {
  const [vx, vy] = towardViewer(projection);
  const lines: string[] = [];

  for (let index = 0; index < count; index++) {
    const angle = (index / count) * Math.PI * 2;
    const nx = Math.cos(angle);
    const ny = Math.sin(angle);

    if (nx * vx + ny * vy < 0.15) {
      continue;
    }

    const x = at.cx + at.radius * nx;
    const y = at.cy + at.radius * ny;

    lines.push(segment([x, y, span.z0 + inset], [x, y, span.z1 - inset], projection));
  }

  return lines.join("");
}

/* the near half of a circle seen from the side */
export function sideArc(
  at: { cx: number; cy: number; radius: number },
  z: number,
  projection: Projection,
  steps = 24,
): string {
  const [vx, vy] = towardViewer(projection);
  const facing = Math.atan2(vy, vx);
  const points: Vec2[] = [];

  for (let step = 0; step <= steps; step++) {
    const angle = facing - Math.PI / 2 + (step / steps) * Math.PI;

    points.push(
      iso(
        [at.cx + at.radius * Math.cos(angle), at.cy + at.radius * Math.sin(angle), z],
        projection,
      ),
    );
  }

  return pathOf(points);
}

export function sideSeam(plan: Plan, z: number, projection: Projection, steps = 8): string {
  const ringPoints = roundedPlan(plan, steps);
  const count = ringPoints.length;
  const counter = signedArea(ringPoints) > 0;
  const [vx, vy] = towardViewer(projection);
  const facing = ringPoints.map(([ax, ay], index) => {
    const [bx, by] = ringPoints[(index + 1) % count] ?? [ax, ay];
    const [nx, ny] = counter ? [by - ay, -(bx - ax)] : [-(by - ay), bx - ax];

    return nx * vx + ny * vy > 1e-9;
  });

  return runsOf(facing, true)
    .map((run) =>
      pathOf(
        run.map((index) => {
          const [x, y] = ringPoints[index] ?? [0, 0];

          return iso([x, y, z], projection);
        }),
      ),
    )
    .join("");
}

export type TickSpan = { from: number; to: number; step: number; every: number };

/* ruler ticks along a top edge, long ones every Nth */
export function topTicks(
  span: TickSpan,
  edge: { at: number; z: number },
  lengths: readonly [number, number],
  projection: Projection,
): { minor: string; major: string } {
  const minor: string[] = [];
  const major: string[] = [];
  const first = Math.ceil(span.from / span.step) * span.step;

  for (
    let at = first, index = Math.round(first / span.step);
    at <= span.to + 1e-9;
    at += span.step, index++
  ) {
    const big = index % span.every === 0;
    const length = big ? lengths[1] : lengths[0];

    (big ? major : minor).push(
      lineOnTop([at, edge.at], [at, edge.at + length], edge.z, projection),
    );
  }

  return { minor: minor.join(""), major: major.join("") };
}
