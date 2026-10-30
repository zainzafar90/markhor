import { INK, MARK_ART } from "../../../harness/harness-mark-paths.ts";
import type { MarkPart, MarkShape } from "../../../harness/harness-mark-shape.ts";
import type { DockAgent } from "./dock-lamp.ts";

export type Mark = { parts: readonly MarkPart[]; fill: string; transform: string };

const GRID = 16;
const INK_SIZE = 12;

function fitTransform(shape: MarkShape): string {
  const [x, y, w, h] = shape.viewBox;
  const scale = INK_SIZE / Math.max(w, h);
  const dx = (GRID - w * scale) / 2 - x * scale;
  const dy = (GRID - h * scale) / 2 - y * scale;

  return `translate(${dx.toFixed(3)} ${dy.toFixed(3)}) scale(${scale.toFixed(5)})`;
}

/* the app's real marks, fitted to a 16 unit grid */
export function markOf(agent: DockAgent): Mark {
  const art = MARK_ART[agent];

  if (art.kind !== "brand") {
    throw new Error(`dock agent ${agent} has no brand mark`);
  }

  const fill = art.color === INK ? "var(--text)" : art.color;

  return { parts: art.shape.parts, fill, transform: fitTransform(art.shape) };
}
