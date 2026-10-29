import type { Vec3 } from "./iso/iso-types.ts";

export function add(a: Vec3, b: Vec3): Vec3 {
  return [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
}

export function sub(a: Vec3, b: Vec3): Vec3 {
  return [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
}

export function scale(a: Vec3, k: number): Vec3 {
  return [a[0] * k, a[1] * k, a[2] * k];
}

export function dot(a: Vec3, b: Vec3): number {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

export function cross(a: Vec3, b: Vec3): Vec3 {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}

export function unit(a: Vec3): Vec3 {
  const length = Math.hypot(a[0], a[1], a[2]) || 1;

  return scale(a, 1 / length);
}

/* ring point at angle a in the plane spanned by u and v */
export function onRing(centre: Vec3, u: Vec3, v: Vec3, radius: number, angle: number): Vec3 {
  return add(centre, add(scale(u, radius * Math.cos(angle)), scale(v, radius * Math.sin(angle))));
}

/* smallest signed turn from b to a, in -PI..PI */
export function turnBetween(a: number, b: number): number {
  const turn = (a - b) % (Math.PI * 2);

  if (turn > Math.PI) {
    return turn - Math.PI * 2;
  }

  return turn < -Math.PI ? turn + Math.PI * 2 : turn;
}
