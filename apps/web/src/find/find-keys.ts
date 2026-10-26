import type { Bindings } from "../shortcuts/shortcut-actions.ts";
import { matchesAction, type MatchEvent } from "../shortcuts/shortcut-match.ts";

type FindKey = Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">;

export function hasCommand(event: Pick<FindKey, "metaKey" | "ctrlKey">, mac: boolean): boolean {
  return mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
}

export function isFindKey(event: MatchEvent, bindings: Bindings): boolean {
  return matchesAction(event, "find.chat", bindings);
}
