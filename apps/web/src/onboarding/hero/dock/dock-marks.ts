import { acpAgentOfKey, harnessOfKey } from "../../../harness/harness-choice.ts";
import { INK, markArt } from "../../../harness/harness-mark-paths.ts";
import type { MarkPart, MarkShape } from "../../../harness/harness-mark-shape.ts";

export type Mark = {
  parts: readonly MarkPart[];
  fill: string;
  transform: string;
  /* set for a line glyph, which has no fill */
  stroke?: string;
};

const GRID = 16;
const INK_SIZE = 12;

function fitTransform(shape: MarkShape): string {
  const [x, y, w, h] = shape.viewBox;
  const scale = INK_SIZE / Math.max(w, h);
  const dx = (GRID - w * scale) / 2 - x * scale;
  const dy = (GRID - h * scale) / 2 - y * scale;

  return `translate(${dx.toFixed(3)} ${dy.toFixed(3)}) scale(${scale.toFixed(5)})`;
}

const GLYPH_BOX: MarkShape = { viewBox: [0, 0, GRID, GRID], parts: [] };

/* the app's real marks on a 16 unit grid; no mark gets the neutral glyph */
export function markOf(key: string): Mark {
  const harness = harnessOfKey(key) ?? "acp";
  const art = markArt(harness, acpAgentOfKey(key));

  if (art.kind === "glyph") {
    return {
      parts: [{ d: art.d }],
      fill: "none",
      stroke: "var(--text)",
      transform: fitTransform(GLYPH_BOX),
    };
  }

  const fill = art.color === INK ? "var(--text)" : art.color;

  return { parts: art.shape.parts, fill, transform: fitTransform(art.shape) };
}
