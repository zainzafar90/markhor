import type { Projection, Vec2, Vec3 } from "./iso-types.ts";

export const AZIMUTH = 45;

export const ELEVATION = 30;

const RADIANS = Math.PI / 180;

const UNIT = Math.sqrt(1.6);

export function cameraOf(projection: Projection): {
  sinA: number;
  cosA: number;
  sinE: number;
  cosE: number;
  k: number;
} {
  const a = projection.azimuth * RADIANS;
  const e = projection.elevation * RADIANS;

  return {
    sinA: Math.sin(a),
    cosA: Math.cos(a),
    sinE: Math.sin(e),
    cosE: Math.cos(e),
    k: projection.scale * UNIT,
  };
}

export function iso([x, y, z]: Vec3, projection: Projection): Vec2 {
  const { origin } = projection;
  const { sinA, cosA, sinE, cosE, k } = cameraOf(projection);

  return [
    origin[0] + (x * sinA - y * cosA) * k,
    origin[1] + ((x * cosA + y * sinA) * sinE - z * cosE) * k,
  ];
}

export function towardViewer(projection: Projection): Vec2 {
  const { sinA, cosA } = cameraOf(projection);

  return [cosA, sinA];
}

export function depthOf([x, y, z]: Vec3, projection: Projection): number {
  const { sinA, cosA, sinE, cosE } = cameraOf(projection);

  return (x * cosA + y * sinA) * cosE + z * sinE;
}

function tenth(value: number): string {
  const text = (Math.round(value * 10) / 10).toFixed(1).replace(/\.0$/, "");

  return text === "-0" ? "0" : text;
}

export function pathOf(points: readonly Vec2[], closed = false): string {
  if (points.length === 0) {
    return "";
  }

  const body = points.map(([x, y], at) => `${at > 0 ? "L" : "M"}${tenth(x)} ${tenth(y)}`);

  return body.join("") + (closed ? "Z" : "");
}

export function coordinate(value: number): string {
  return tenth(value);
}

export type FitOptions = { pad?: number; azimuth?: number };

/* scales and centres the points so the object fills its figure */
export function fitProjection(
  points: readonly Vec3[],
  width: number,
  height: number,
  options: FitOptions = {},
): Projection {
  const { pad = 24, azimuth = AZIMUTH } = options;
  const unit: Projection = { origin: [0, 0], scale: 1, azimuth, elevation: ELEVATION };
  const flat = points.map((point) => iso(point, unit));
  const xs = flat.map(([x]) => x);
  const ys = flat.map(([, y]) => y);
  const left = Math.min(...xs);
  const right = Math.max(...xs);
  const up = Math.min(...ys);
  const down = Math.max(...ys);
  const scale = Math.min((width - pad * 2) / (right - left), (height - pad * 2) / (down - up));

  return {
    origin: [width / 2 - ((left + right) / 2) * scale, height / 2 - ((up + down) / 2) * scale],
    scale,
    azimuth,
    elevation: ELEVATION,
  };
}
