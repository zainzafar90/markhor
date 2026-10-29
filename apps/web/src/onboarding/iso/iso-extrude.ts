import { cameraOf, iso, pathOf, towardViewer } from "./iso-projection.ts";
import { convexHull, oriented, runsOf, signedArea } from "./iso-ring-math.ts";
import type { Projection, SolidPaths, Vec2 } from "./iso-types.ts";

const SHADES = 4;

const ORIGIN: Vec2 = [0, 0];

export type ExtrudeOptions = { convex?: boolean; bevel?: number };

function at(points: readonly Vec2[], index: number): Vec2 {
  return points[index % points.length] ?? ORIGIN;
}

function normalsOf(ring: readonly Vec2[]): Vec2[] {
  const counter = signedArea(ring) > 0;

  return ring.map(([ax, ay], index) => {
    const [bx, by] = at(ring, index + 1);
    const dx = bx - ax;
    const dy = by - ay;
    const length = Math.hypot(dx, dy) || 1;

    return counter ? [dy / length, -dx / length] : [-dy / length, dx / length];
  });
}

function sideQuad(top: readonly Vec2[], bottom: readonly Vec2[], index: number): string {
  const next = index + 1;

  return pathOf(
    oriented([at(top, index), at(top, next), at(bottom, next), at(bottom, index)]),
    true,
  );
}

function shadesOf(
  facing: readonly boolean[],
  normals: readonly Vec2[],
  quad: (index: number) => string,
  projection: Projection,
): string[] {
  const { sinA, cosA } = cameraOf(projection);
  const buckets: string[][] = Array.from({ length: SHADES }, () => []);

  facing.forEach((front, index) => {
    if (!front) {
      return;
    }

    const [nx, ny] = at(normals, index);
    const lit = (nx * -sinA + ny * cosA + 1) / 2;
    const shade = Math.min(SHADES - 1, Math.max(0, Math.floor(lit * SHADES)));

    buckets[shade]?.push(quad(index));
  });

  return buckets.map((paths) => paths.join(""));
}

function bevelOf(
  ring: readonly Vec2[],
  normals: readonly Vec2[],
  facing: readonly boolean[],
  top: readonly Vec2[],
  edge: { z: number; by: number },
  projection: Projection,
): string {
  const inset = ring.map(([x, y], index) => {
    const [ax, ay] = at(normals, index + ring.length - 1);
    const [bx, by] = at(normals, index);
    const length = Math.hypot(ax + bx, ay + by) || 1;

    return iso(
      [x - ((ax + bx) / length) * edge.by, y - ((ay + by) / length) * edge.by, edge.z],
      projection,
    );
  });

  return runsOf(facing, true)
    .map((run) => {
      const first = run[0] ?? 0;
      const last = run[run.length - 1] ?? 0;

      return pathOf([at(top, first), ...run.slice(1, -1).map((i) => at(inset, i)), at(top, last)]);
    })
    .join("");
}

function outlineOf(
  facing: readonly boolean[],
  top: readonly Vec2[],
  bottom: readonly Vec2[],
  height: number,
): { outline: string; crease: string } {
  const count = facing.length;
  const outline: string[] = [];
  const crease: string[] = [];

  for (const run of runsOf(facing, false)) {
    outline.push(pathOf(run.map((index) => at(top, index))));
  }

  for (const run of runsOf(facing, true)) {
    crease.push(pathOf(run.map((index) => at(top, index))));

    if (height > 0) {
      outline.push(pathOf(run.map((index) => at(bottom, index))));
    }
  }

  if (height <= 0) {
    return { outline: outline.join(""), crease: crease.join("") };
  }

  for (let index = 0; index < count; index++) {
    if (facing[(index + count - 1) % count] !== facing[index]) {
      outline.push(pathOf([at(top, index), at(bottom, index)]));
    }
  }

  return { outline: outline.join(""), crease: crease.join("") };
}

function fillOf(
  convex: boolean,
  top: readonly Vec2[],
  bottom: readonly Vec2[],
  quads: readonly string[],
): string {
  if (convex) {
    return pathOf(convexHull([...top, ...bottom]), true);
  }

  return [pathOf(oriented(top), true), pathOf(oriented(bottom), true), ...quads].join("");
}

/* a prism: the ring lifted from z by height, shaded by facing */
export function extrude(
  ring: readonly Vec2[],
  z: number,
  height: number,
  projection: Projection,
  options: ExtrudeOptions = {},
): SolidPaths {
  const [vx, vy] = towardViewer(projection);
  const normals = normalsOf(ring);
  const facing = normals.map(([nx, ny]) => nx * vx + ny * vy > 1e-9);
  const top = ring.map(([x, y]) => iso([x, y, z + height], projection));
  const bottom = ring.map(([x, y]) => iso([x, y, z], projection));
  const quad = (index: number): string => sideQuad(top, bottom, index);
  const quads = facing.flatMap((front, index) => (front ? [quad(index)] : []));
  const lines = outlineOf(facing, top, bottom, height);
  const by = options.bevel ?? 0;
  const edge = { z: z + height, by };

  return {
    fill: fillOf(options.convex ?? true, top, bottom, quads),
    outline: lines.outline,
    crease: lines.crease,
    top: pathOf(oriented(top), true),
    shades: height > 0 ? shadesOf(facing, normals, quad, projection) : [],
    bevel: by > 0 ? bevelOf(ring, normals, facing, top, edge, projection) : undefined,
  };
}
