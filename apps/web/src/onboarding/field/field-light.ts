export type Point = { x: number; y: number };

export type Pointer = Point & { a: number };

export type Lights = {
  pointer: Pointer | null;
  glare: number | null;
};

export const NO_LIGHTS: Lights = { pointer: null, glare: null };

export const POINTER_R = 180;

const POINTER_A = 0.34;

const GLARE_EVERY = 7;

const GLARE_SWEEP = 2.2;

const GLARE_W = 110;

const GLARE_A = 0.2;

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

export function glareGain(glare: number | null, x: number, y: number): number {
  if (glare === null) {
    return 0;
  }

  const d = (x + y * SLOPE - glare) / GLARE_W;

  return GLARE_A * Math.exp(-d * d);
}

export function pointerGain(pointer: Pointer | null, x: number, y: number): number {
  if (pointer === null || pointer.a <= 0) {
    return 0;
  }

  const d2 = ((x - pointer.x) ** 2 + (y - pointer.y) ** 2) / (POINTER_R * POINTER_R);

  return POINTER_A * pointer.a * Math.exp(-d2);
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
