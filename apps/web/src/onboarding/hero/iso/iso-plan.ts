import { iso } from "./iso-projection.ts";
import type { Plan, Projection, Vec2, Vec3 } from "./iso-types.ts";

const RADIANS = Math.PI / 180;

export function roundedPlan(plan: Plan, steps = 8): Vec2[] {
  const { x, y, w, d, r } = plan;
  const radius = Math.max(0, Math.min(r, w / 2, d / 2));
  const arcs: readonly Vec3[] = [
    [x + w - radius, y + radius, -90],
    [x + w - radius, y + d - radius, 0],
    [x + radius, y + d - radius, 90],
    [x + radius, y + radius, 180],
  ];
  const count = radius > 0 ? steps : 0;
  const out: Vec2[] = [];

  for (const [cx, cy, start] of arcs) {
    for (let step = 0; step <= count; step++) {
      const sweep = count > 0 ? (90 * step) / count : 45;
      const angle = (start + sweep) * RADIANS;

      out.push([cx + radius * Math.cos(angle), cy + radius * Math.sin(angle)]);
    }
  }

  return out;
}

export function circleRing(cx: number, cy: number, radius: number, steps = 40): Vec2[] {
  return Array.from({ length: steps }, (_, step) => {
    const angle = (step / steps) * Math.PI * 2;

    return [cx + radius * Math.cos(angle), cy + radius * Math.sin(angle)];
  });
}

export function insetPlan({ x, y, w, d, r }: Plan, by: number): Plan {
  return { x: x + by, y: y + by, w: w - by * 2, d: d - by * 2, r: Math.max(0, r - by) };
}

export function corners({ x, y, w, d }: Plan, inset = 0): Vec2[] {
  return [
    [x + inset, y + inset],
    [x + w - inset, y + inset],
    [x + inset, y + d - inset],
    [x + w - inset, y + d - inset],
  ];
}

export function boxCorners({ x, y, w, d }: Plan, z0: number, z1: number): Vec3[] {
  const out: Vec3[] = [];

  for (const px of [x, x + w]) {
    for (const py of [y, y + d]) {
      out.push([px, py, z0], [px, py, z1]);
    }
  }

  return out;
}

export function dotGrid(
  origin: Vec2,
  grid: { columns: number; rows: number; gap: number },
  z: number,
  projection: Projection,
): Vec2[] {
  const dots: Vec2[] = [];

  for (let row = 0; row < grid.rows; row++) {
    for (let column = 0; column < grid.columns; column++) {
      dots.push(iso([origin[0] + column * grid.gap, origin[1] + row * grid.gap, z], projection));
    }
  }

  return dots;
}
