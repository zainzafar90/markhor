import { dataCodewords, interleave } from "./qr-codewords.ts";
import { drawFormat, drawFunctionPatterns, newGrid, placeData, type Grid } from "./qr-grid.ts";
import { MASK_COUNT, applyMask, penalty } from "./qr-mask.ts";
import { chooseVersion } from "./qr-spec.ts";

/* dark[y][x]; the caller adds the quiet zone */
export type QrResult = { kind: "ok"; size: number; dark: boolean[][] } | { kind: "too_long" };

function withMask(base: Grid, mask: number): Grid {
  const grid: Grid = {
    size: base.size,
    dark: base.dark.map((row) => [...row]),
    fixed: base.fixed.map((row) => [...row]),
  };

  applyMask(grid, mask);
  drawFormat(grid, mask);

  return grid;
}

function bestMasked(base: Grid): Grid {
  let best = withMask(base, 0);
  let bestScore = penalty(best);

  for (let mask = 1; mask < MASK_COUNT; mask += 1) {
    const candidate = withMask(base, mask);
    const score = penalty(candidate);

    if (score < bestScore) {
      best = candidate;
      bestScore = score;
    }
  }

  return best;
}

/* byte mode, error level M; too_long is never cut short */
export function encodeQr(text: string): QrResult {
  const bytes = new TextEncoder().encode(text);
  const version = chooseVersion(bytes.length);

  if (version === null) {
    return { kind: "too_long" };
  }

  const base = newGrid(version);

  drawFunctionPatterns(base, version);
  placeData(base, interleave(dataCodewords(bytes, version), version));

  const { size, dark } = bestMasked(base);

  return { kind: "ok", size, dark };
}
