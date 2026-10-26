import { comboFromEvent, type Combo, type KeyEventLike } from "./shortcut-combo.ts";

export type Recorded =
  | { kind: "keep-listening" }
  | { kind: "cancel" }
  | { kind: "clear" }
  | { kind: "passthrough" }
  | { kind: "combo"; combo: Combo };

function bare(event: KeyEventLike): boolean {
  return !event.ctrlKey && !event.metaKey && !event.altKey && !event.shiftKey;
}

/* what one key press means while a shortcut chip is recording */
export function readRecordedKey(event: KeyEventLike): Recorded {
  if (event.key === "Escape" && bare(event)) {
    return { kind: "cancel" };
  }

  if ((event.key === "Backspace" || event.key === "Delete") && bare(event)) {
    return { kind: "clear" };
  }

  /* Tab alone must keep moving focus */
  if (event.key === "Tab" && !event.ctrlKey && !event.metaKey && !event.altKey) {
    return { kind: "passthrough" };
  }

  const combo = comboFromEvent(event);

  return combo === null ? { kind: "keep-listening" } : { kind: "combo", combo };
}
