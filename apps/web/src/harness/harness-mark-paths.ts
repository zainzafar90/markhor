import type { Harness } from "../contract/harness-contract.ts";
import { ANTIGRAVITY_SHAPE } from "./harness-mark-antigravity.ts";
import { CLAUDE_SHAPE } from "./harness-mark-claude.ts";
import { CODEX_SHAPE } from "./harness-mark-codex.ts";
import { CURSOR_SHAPE } from "./harness-mark-cursor.ts";
import { OPENCODE_SHAPE } from "./harness-mark-opencode.ts";
import { PI_SHAPE } from "./harness-mark-pi.ts";
import type { MarkShape } from "./harness-mark-shape.ts";

export type MarkArt =
  | { kind: "brand"; shape: MarkShape; color: string }
  | { kind: "glyph"; d: string; stroke: string };

export const INK = "currentColor";

export const MARK_ART: Record<Harness, MarkArt> = {
  claude: { kind: "brand", shape: CLAUDE_SHAPE, color: "#d97757" },
  codex: { kind: "brand", shape: CODEX_SHAPE, color: INK },
  opencode: { kind: "brand", shape: OPENCODE_SHAPE, color: INK },
  pi: { kind: "brand", shape: PI_SHAPE, color: INK },
  cursor: { kind: "brand", shape: CURSOR_SHAPE, color: INK },
  acp: { kind: "glyph", d: "M6 1.5v4M10 1.5v4M4 5.5h8v3a4 4 0 0 1-8 0zM8 12.5v2", stroke: INK },
  fake: { kind: "glyph", d: "M3 3h10v10H3z", stroke: INK },
};

const ANTIGRAVITY_ART: MarkArt = { kind: "brand", shape: ANTIGRAVITY_SHAPE, color: INK };

/* an ACP agent with its own brand mark keeps it */
export function markArt(harness: Harness, acpAgent?: string | null): MarkArt {
  return harness === "acp" && acpAgent === "antigravity" ? ANTIGRAVITY_ART : MARK_ART[harness];
}
