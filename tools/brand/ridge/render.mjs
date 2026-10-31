import { mkdirSync } from "node:fs";

import { rng } from "./noise.mjs";
import { writePng } from "./png.mjs";
import { buildTerrain, MAP_D, MAP_W, shadows } from "./terrain.mjs";

const OUT_W = 2400;
const OUT_H = 800;
const SKY_W = 2400;
const SKY_H = 1500;
const CREST_POINTS = 240;
const HEIGHT_SCALE = 520;
const CAMERA = { tilt: 0.94, near: 60, far: MAP_D - 40 };
const out = process.argv[2];

mkdirSync(out, { recursive: true });

const map = buildTerrain(11);
const sun = { x: -0.78, y: 0.42, z: -0.42 };
const shadow = shadows(map, sun, 1 / HEIGHT_SCALE);

function shadeAt(x, z) {
  const i = z * MAP_W + x;
  const dx = (map[i + 1] - map[i - 1]) * HEIGHT_SCALE * 0.5;
  const dz = (map[i + MAP_W] - map[i - MAP_W]) * HEIGHT_SCALE * 0.5;
  const norm = Math.hypot(dx, dz, 1);
  const lit = Math.max(0, (-dx * sun.x - dz * sun.z + sun.y) / norm / 1.02) ** 2.1;
  const steep = 1 / norm;
  const snow = Math.min(1, Math.max(0, (map[i] - 0.3) * 2)) * steep ** 3;

  return { lit: (lit + snow * 0.4) * (0.05 + 0.95 * shadow[i]), steep };
}

/* the base dissolves into the page */
function groundFade(y) {
  const t = Math.min(1, Math.max(0, (y / OUT_H - 0.76) / 0.22));

  return (1 - t) ** 2;
}

/* front to back per column: the first thing seen wins */
function project() {
  const lit = new Float32Array(OUT_W * OUT_H);
  const crest = new Float32Array(OUT_W).fill(OUT_H);

  for (let sx = 0; sx < OUT_W; sx++) {
    let top = OUT_H;
    const u = sx / OUT_W;

    for (let z = CAMERA.near; z < CAMERA.far; z += z < 400 ? 1 : 1.5) {
      const depth = z / MAP_D;
      const wx = Math.round(MAP_W * (0.5 + (u - 0.5) * (0.82 + depth * 0.36)));
      const wz = Math.round(z);

      if (wx < 2 || wx >= MAP_W - 2 || wz < 2 || wz >= MAP_D - 2) {
        continue;
      }

      const height = map[wz * MAP_W + wx];
      const sy = OUT_H * (1.06 - depth * 0.3 - height * CAMERA.tilt * (1 - depth * 0.28));

      if (sy >= top) {
        continue;
      }

      const { lit: tone } = shadeAt(wx, wz);
      const fade = 1 - depth * 0.62;

      for (let y = Math.max(0, Math.floor(sy)); y < top; y++) {
        lit[y * OUT_W + sx] = tone * fade * groundFade(y);
      }

      top = Math.max(0, Math.floor(sy));
    }

    crest[sx] = top;
  }

  return { lit, crest };
}

/* blur of white noise, rescaled: grain that clumps like ink */
function inkNoise(seed, width, height) {
  const random = rng(seed);
  const white = Float32Array.from({ length: width * height }, () => random());
  /* the unblurred border stays empty */
  const clumped = new Float32Array(width * height).fill(1);

  for (let y = 2; y < height - 2; y++) {
    for (let x = 2; x < width - 2; x++) {
      let sum = 0;

      for (let dy = -1; dy <= 1; dy++) {
        for (let dx = -1; dx <= 1; dx++) {
          sum += white[(y + dy) * width + x + dx];
        }
      }

      clumped[y * width + x] = 0.5 + (sum / 9 - 0.5) * 3.1;
    }
  }

  return clumped;
}

/* soft tone plus grain, as the brand board prints it */
function stipple(tone, seed, gain, width = OUT_W, height = OUT_H) {
  const noise = inkNoise(seed, width, height);
  const alpha = new Uint8Array(width * height * 4);

  for (let i = 0; i < width * height; i++) {
    const value = Math.min(1, Math.max(0, tone[i] * gain));
    const quiet = Math.min(1, value / 0.06);
    const edge = quiet * Math.min(1, Math.max(0, (value ** 0.8 * 1.1 - noise[i]) * 7 + 0.5));
    const a = Math.min(1, value * 0.22 + edge * (0.3 + value * 0.7));

    alpha.set([255, 255, 255, Math.round(a * 255)], i * 4);
  }

  return alpha;
}

const { lit, crest } = project();

/* a bright edge whose grain falls away from it */
function arc(x, y, cx, cy, radius, reach, from, to) {
  const d = Math.hypot(x - cx, y - cy) - radius;

  if (d < 0) {
    return 0;
  }

  const angle = Math.atan2(y - cy, x - cx);
  const t = (angle - from) / (to - from);

  if (t < 0 || t > 1) {
    return 0;
  }

  return Math.exp(-d / reach) * Math.sin(Math.PI * t) ** 1.8;
}

/* the horns rise behind the summit; the mountain hides their base */
function sky(summitX, summitY) {
  const tone = new Float32Array(SKY_W * SKY_H);

  for (let y = 0; y < SKY_H; y++) {
    for (let x = 0; x < SKY_W; x++) {
      const groundY = (crest[x] ?? OUT_H) + SKY_H - OUT_H;

      if (y >= groundY) {
        continue;
      }

      const sy = summitY + SKY_H - OUT_H;
      const horn =
        arc(x, y, summitX - 40, sy + 720, 800, 46, -Math.PI * 0.86, -Math.PI * 0.16) * 0.5 +
        arc(x, y, summitX + 280, sy + 470, 540, 30, -Math.PI * 0.94, -Math.PI * 0.36) * 0.28;
      const glow = Math.exp(-Math.hypot(x - summitX, (y - sy) * 1.2) / 190) * 0.12;

      tone[y * SKY_W + x] = horn + glow;
    }
  }

  return tone;
}

const summitX = crest.indexOf(Math.min(...crest));
const summitY = crest[summitX];

writePng(`${out}/ridge-lit.png`, OUT_W, OUT_H, stipple(lit, 21, 1.5));
writePng(`${out}/ridge-night.png`, OUT_W, OUT_H, stipple(lit, 22, 0.56));
writePng(`${out}/ridge-sky.png`, SKY_W, SKY_H, stipple(sky(summitX, summitY), 23, 1, SKY_W, SKY_H));

const points = Array.from({ length: CREST_POINTS + 1 }, (_, i) =>
  Math.round(crest[Math.min(OUT_W - 1, Math.round((i * OUT_W) / CREST_POINTS))]),
);

console.log(JSON.stringify({ summitX, summitY, points }));
