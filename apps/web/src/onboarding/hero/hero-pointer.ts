export type Point = { x: number; y: number };

export type Pointer = Point & { a: number };

const GLARE_EVERY = 7;

const GLARE_SWEEP = 2.2;

const GLARE_W = 110;

const SLOPE = 0.55;

function ease(t: number): number {
  return t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2;
}

/* band position along the diagonal, null between sweeps */
export function glareAt(t: number, width: number, height: number): number | null {
  const phase = (t + GLARE_EVERY - 1.5) % GLARE_EVERY;

  if (phase > GLARE_SWEEP) {
    return null;
  }

  const reach = width + height * SLOPE + GLARE_W * 4;

  return ease(phase / GLARE_SWEEP) * reach - GLARE_W * 2;
}

/* frame-rate independent chase toward the target */
export function follow(from: Pointer, to: Point, seen: boolean, dt: number): Pointer {
  const k = 1 - Math.exp(-dt * 7);
  const fade = 1 - Math.exp(-dt * 3);

  return {
    x: from.x + (to.x - from.x) * k,
    y: from.y + (to.y - from.y) * k,
    a: from.a + ((seen ? 1 : 0) - from.a) * fade,
  };
}
