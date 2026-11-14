import type { ScrollReading } from "../view/transcript-follow.ts";

const AWAY_SHARE = 1 / 3;

export type JumpGlyph = "dots" | "arrow";

/* shown past a third of the view */
export function showJumpToBottom(reading: ScrollReading): boolean {
  const gap = reading.scrollHeight - reading.scrollTop - reading.clientHeight;

  return reading.clientHeight > 0 && gap > reading.clientHeight * AWAY_SHARE;
}

export function jumpGlyph(working: boolean): JumpGlyph {
  return working ? "dots" : "arrow";
}

export function jumpLabel(working: boolean): string {
  return working ? "Jump to bottom, agent is working" : "Jump to bottom";
}
