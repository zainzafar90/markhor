import { clampLabel, plain } from "../activity/activity-text.ts";

const EDGE_EMPHASIS = /(^|\s)[*_]+(?=\S)|(?<=\S)[*_]+(?=\s|$)/g;

/* first line as plain text, secrets masked */
export function reasoningPreview(text: string): string {
  const first = text.split("\n").find((line) => line.trim().length > 0) ?? "";
  const flat = plain(first).replace(EDGE_EMPHASIS, "$1").replace(/\s+/g, " ").trim();

  return clampLabel(flat);
}
