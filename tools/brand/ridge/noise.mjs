/* seeded noise, no dependencies, so renders repeat exactly */
export function rng(seed) {
  let s = seed >>> 0;

  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function gradientNoise(seed) {
  const random = rng(seed);
  const size = 512;
  const perm = new Uint16Array(size * 2);
  const gx = new Float32Array(size);
  const gy = new Float32Array(size);

  for (let i = 0; i < size; i++) {
    const a = random() * Math.PI * 2;
    gx[i] = Math.cos(a);
    gy[i] = Math.sin(a);
    perm[i] = i;
  }

  for (let i = size - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [perm[i], perm[j]] = [perm[j], perm[i]];
  }

  perm.copyWithin(size, 0, size);

  const fade = (t) => t * t * t * (t * (t * 6 - 15) + 10);
  const dot = (ix, iy, x, y) => {
    const g = perm[(perm[ix & 511] + iy) & 511];

    return gx[g] * x + gy[g] * y;
  };

  return (x, y) => {
    const ix = Math.floor(x);
    const iy = Math.floor(y);
    const fx = x - ix;
    const fy = y - iy;
    const u = fade(fx);
    const v = fade(fy);
    const a = dot(ix, iy, fx, fy);
    const b = dot(ix + 1, iy, fx - 1, fy);
    const c = dot(ix, iy + 1, fx, fy - 1);
    const d = dot(ix + 1, iy + 1, fx - 1, fy - 1);

    return (a + (b - a) * u + (c - a + (a - b - c + d) * u) * v) * 1.5;
  };
}

/* sharp crests, smooth valleys */
export function ridged(noise, x, y, octaves) {
  let total = 0;
  let amp = 0.55;
  let freq = 1;
  let weight = 1;

  for (let i = 0; i < octaves; i++) {
    const n = 1 - Math.abs(noise(x * freq + i * 7.3, y * freq - i * 3.1));
    const signal = n * n * weight;

    total += signal * amp;
    weight = Math.min(1, Math.max(0, signal * 2.2));
    freq *= 2.03;
    amp *= 0.5;
  }

  return total;
}
