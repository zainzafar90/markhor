import type { TurnSummary } from "../contract/git/turn-diff-contract.ts";
import { turnRowText } from "../git/turn-diff-text.ts";

export function columnDiffText(turns: readonly TurnSummary[]): string {
  const newest = turns.at(-1);

  if (newest === undefined) {
    return "No turn yet";
  }

  if (newest.state === "running") {
    return "Still working";
  }

  return turnRowText(newest) ?? "No file changes";
}
