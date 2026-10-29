import { iso } from "./iso-projection.ts";
import type { Projection, Vec2 } from "./iso-types.ts";

function thousandth(value: number): number {
  return Math.round(value * 1000) / 1000;
}

function axesAt(at: Vec2, z: number, projection: Projection) {
  const origin = iso([at[0], at[1], z], projection);
  const along = (point: readonly [number, number, number]): Vec2 => {
    const [px, py] = iso(point, projection);

    return [px - origin[0], py - origin[1]];
  };

  return {
    origin,
    x: along([at[0] + 1, at[1], z]),
    y: along([at[0], at[1] + 1, z]),
    z: along([at[0], at[1], z + 1]),
  };
}

function matrixOf(u: Vec2, v: Vec2, origin: Vec2): string {
  const parts = [u[0], u[1], v[0], v[1], origin[0], origin[1]].map(thousandth);

  return `matrix(${parts.join(" ")})`;
}

/* flat art laid on a top face */
export function topMatrix(at: Vec2, z: number, projection: Projection): string {
  const { origin, x, y } = axesAt(at, z, projection);

  return matrixOf(x, y, origin);
}

/* flat art stood on a vertical face, left or right */
export function sideMatrix(
  at: Vec2,
  z: number,
  projection: Projection,
  face: "left" | "right",
): string {
  const { origin, x, y, z: up } = axesAt(at, z, projection);
  const down: Vec2 = [-up[0], -up[1]];

  return face === "left" ? matrixOf(x, down, origin) : matrixOf([-y[0], -y[1]], down, origin);
}
