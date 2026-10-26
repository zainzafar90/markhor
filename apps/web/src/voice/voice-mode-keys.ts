import { holdKeyAction, type HoldKeyEvent } from "../dictation/dictation-hold-key.ts";
import type { Combo } from "../shortcuts/shortcut-combo.ts";

export type VoiceKeyEvent = HoldKeyEvent & Pick<KeyboardEvent, "isComposing">;

export type VoiceShortcutAction = "press" | "swallow" | "none";

/* swallow: a held key repeating must not reach the page either */
export function voiceShortcutAction(
  event: VoiceKeyEvent,
  combo: Combo | null,
): VoiceShortcutAction {
  if (combo === null || event.isComposing) {
    return "none";
  }

  const action = holdKeyAction("keydown", event, combo);

  if (action === "press") {
    return "press";
  }

  return action === "repeat" ? "swallow" : "none";
}

/* a shell program owns Escape in a terminal */
export function isEndKey(event: VoiceKeyEvent, inTerminal: boolean): boolean {
  return event.key === "Escape" && !event.isComposing && !inTerminal;
}
