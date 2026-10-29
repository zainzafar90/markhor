import type { Vec2 } from "./iso-types.ts";

export function signedArea(points: readonly Vec2[]): number {
  let area = 0;

  for (let index = 0; index < points.length; index++) {
    const [ax, ay] = points[index] ?? [0, 0];
    const [bx, by] = points[(index + 1) % points.length] ?? [0, 0];

    area += ax * by - bx * ay;
  }

  return area / 2;
}

export function oriented(points: readonly Vec2[]): Vec2[] {
  return signedArea(points) < 0 ? points.toReversed() : [...points];
}

function cross(o: Vec2, a: Vec2, b: Vec2): number {
  return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
}

function chain(points: readonly Vec2[]): Vec2[] {
  const out: Vec2[] = [];

  for (const point of points) {
    while (out.length >= 2) {
      const [o, a] = [out[out.length - 2], out[out.length - 1]];

      if (o === undefined || a === undefined || cross(o, a, point) > 0) {
        break;
      }

      out.pop();
    }

    out.push(point);
  }

  return out;
}

export function convexHull(points: readonly Vec2[]): Vec2[] {
  const sorted = points.toSorted((a, b) => a[0] - b[0] || a[1] - b[1]);

  if (sorted.length < 3) {
    return sorted;
  }

  const lower = chain(sorted);
  const upper = chain(sorted.toReversed());

  return [...lower.slice(0, -1), ...upper.slice(0, -1)];
}

/* index runs where flags equal want, wrapping round the ring */
export function runsOf(flags: readonly boolean[], want: boolean): number[][] {
  const count = flags.length;
  const start = flags.findIndex((flag, index) => flag !== flags[(index + count - 1) % count]);

  if (start < 0) {
    return flags[0] === want
      ? [Array.from({ length: count + 1 }, (_, index) => index % count)]
      : [];
  }

  const runs: number[][] = [];
  let run: number[] | null = null;

  for (let step = 0; step < count; step++) {
    const index = (start + step) % count;

    if (flags[index] === want) {
      run ??= [index];
      run.push((index + 1) % count);
    } else if (run) {
      runs.push(run);
      run = null;
    }
  }

  if (run) {
    runs.push(run);
  }

  return runs;
}
