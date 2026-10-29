import { MARK_PATHS } from "../../../harness/harness-mark-paths.ts";
import type { DockAgent } from "./dock-lamp.ts";

export type Mark = { d: string; stroke: string };

const PI: Mark = {
  d: "M3 4.5h10M6 4.5v8.5M10.5 4.5v6.8q0 1.7 1.8 1.7",
  stroke: "var(--text-muted)",
};

/* the glyphs the rest of the app draws, on a 16 unit grid */
export function markOf(agent: DockAgent): Mark {
  return agent === "pi" ? PI : MARK_PATHS[agent];
}
