import type { ComposerTrigger } from "./composer-trigger.ts";

export type DismissedTrigger = { start: number; char: string; query: string };

export function isDismissed(
  found: ComposerTrigger | null,
  dismissed: DismissedTrigger | null,
): boolean {
  return found !== null && found.start === dismissed?.start && found.query === dismissed.query;
}
