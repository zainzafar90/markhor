import type { Pointer } from "../field/field-light.ts";

export const MAX_TILT = 3;

const RANGE = 480;

export type Box = { w: number; h: number };

export type Tilt = { x: number; y: number };

export type Spec = { x: number; y: number; a: number };

export function clamp(value: number, low: number, high: number): number {
  return Math.min(high, Math.max(low, value));
}

/* degrees about each axis, never beyond MAX_TILT */
export function tiltOf(pointer: Pointer | null, box: Box): Tilt {
  if (pointer === null) {
    return { x: 0, y: 0 };
  }

  const nx = clamp((pointer.x - box.w / 2) / RANGE, -1, 1);
  const ny = clamp((pointer.y - box.h / 2) / RANGE, -1, 1);

  return { x: -ny * MAX_TILT * pointer.a, y: nx * MAX_TILT * pointer.a };
}

export const REST_SPEC: Spec = { x: 0.36, y: 0.42, a: 0.8 };

/* highlight centre as a 0..1 fraction of the drawing */
export function specOf(pointer: Pointer | null, box: Box): Spec {
  if (pointer === null || box.w <= 0 || box.h <= 0) {
    return REST_SPEC;
  }

  const x = clamp(pointer.x / box.w, -0.15, 1.15);
  const y = clamp(pointer.y / box.h, -0.15, 1.15);
  const a = REST_SPEC.a + (1 - REST_SPEC.a) * pointer.a;

  return {
    x: REST_SPEC.x + (x - REST_SPEC.x) * pointer.a,
    y: REST_SPEC.y + (y - REST_SPEC.y) * pointer.a,
    a,
  };
}
