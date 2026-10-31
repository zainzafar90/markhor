import { gradientNoise, ridged, rng } from "./noise.mjs";

export const MAP_W = 2400;
export const MAP_D = 1400;

function gaussian(x, z, cx, cz, sx, sz) {
  return Math.exp(-(((x - cx) ** 2) / sx + ((z - cz) ** 2) / sz));
}

/* low on the left, one big massif on the right */
function envelope(x, z) {
  const peak = gaussian(x, z, 0.84, 0.5, 0.02, 0.05);
  const shoulder = gaussian(x, z, 0.72, 0.58, 0.012, 0.03) * 0.4;
  const far = gaussian(x, z, 0.98, 0.7, 0.02, 0.04) * 0.45;
  const foothills = 0.07 + 0.09 * Math.min(1, x * 1.4);

  return foothills + peak + shoulder + far;
}

/* flat triangles on a jittered grid give the low-poly facets */
function facetGrid(height, cell, seed) {
  const random = rng(seed);
  const cols = Math.ceil(MAP_W / cell) + 2;
  const rows = Math.ceil(MAP_D / cell) + 2;
  const heights = new Float32Array(cols * rows);

  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      const jx = (random() - 0.5) * cell * 0.7;
      const jz = (random() - 0.5) * cell * 0.7;

      heights[r * cols + c] = height((c * cell + jx) / MAP_W, (r * cell + jz) / MAP_D);
    }
  }

  return (px, pz) => {
    const gx = px / cell;
    const gz = pz / cell;
    const c = Math.floor(gx);
    const r = Math.floor(gz);
    const fx = gx - c;
    const fz = gz - r;
    const at = (cc, rr) => heights[rr * cols + cc];
    const a = at(c, r);
    const b = at(c + 1, r);
    const d = at(c, r + 1);
    const e = at(c + 1, r + 1);

    if (fx + fz < 1) {
      return a + (b - a) * fx + (d - a) * fz;
    }

    return e + (d - e) * (1 - fx) + (b - e) * (1 - fz);
  };
}

export function buildTerrain(seed) {
  const noise = gradientNoise(seed);
  const warp = gradientNoise(seed + 1);
  const raw = (x, z) => {
    const wx = x + warp(x * 3, z * 3) * 0.035;
    const wz = z + warp(x * 3 + 9, z * 3 + 4) * 0.035;

    return envelope(x, z) * ridged(noise, wx * 3.6, wz * 2.8, 8);
  };
  const facets = facetGrid(raw, 17, seed + 2);
  const map = new Float32Array(MAP_W * MAP_D);

  for (let z = 0; z < MAP_D; z++) {
    for (let x = 0; x < MAP_W; x++) {
      const smooth = raw(x / MAP_W, z / MAP_D);

      map[z * MAP_W + x] = 0.6 * facets(x, z) + 0.4 * smooth;
    }
  }

  return map;
}

/* sweeps toward the sun; 1 lit, 0 in shadow */
export function shadows(map, sun, scale) {
  const out = new Float32Array(MAP_W * MAP_D).fill(1);
  const len = Math.hypot(sun.x, sun.z);
  const dx = sun.x / len;
  const dz = sun.z / len;
  const rise = (sun.y / len) / scale;

  for (let z = 0; z < MAP_D; z++) {
    for (let x = 0; x < MAP_W; x++) {
      const start = map[z * MAP_W + x];

      for (let t = 3; t < 420; t += 3) {
        const sx = Math.round(x + dx * t);
        const sz = Math.round(z + dz * t);

        if (sx < 0 || sz < 0 || sx >= MAP_W || sz >= MAP_D) {
          break;
        }

        if (map[sz * MAP_W + sx] > start + t * rise) {
          out[z * MAP_W + x] = 0;
          break;
        }
      }
    }
  }

  return out;
}
