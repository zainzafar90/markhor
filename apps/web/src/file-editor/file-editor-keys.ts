import type { Bindings } from "../shortcuts/shortcut-actions.ts";
import { matchesAction, type MatchEvent } from "../shortcuts/shortcut-match.ts";

export function isSaveKey(event: MatchEvent, bindings: Bindings): boolean {
  return matchesAction(event, "editor.save", bindings);
}
