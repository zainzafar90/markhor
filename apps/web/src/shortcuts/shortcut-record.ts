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

/* meaning of a key while recording */
export function readRecordedKey(event: KeyEventLike): Recorded {
  if (event.key === "Escape" && bare(event)) {
    return { kind: "cancel" };
  }

  if ((event.key === "Backspace" || event.key === "Delete") && bare(event)) {
    return { kind: "clear" };
  }

  /* tab alone must keep moving focus */
  if (event.key === "Tab" && !event.ctrlKey && !event.metaKey && !event.altKey) {
    return { kind: "passthrough" };
  }

  const combo = comboFromEvent(event);

  return combo === null ? { kind: "keep-listening" } : { kind: "combo", combo };
}

/* the chip that is recording owns every key */
export function isRecordingTarget(target: EventTarget | null): boolean {
  return (
    typeof Element !== "undefined" &&
    target instanceof Element &&
    target.closest('.shortcut-chip[aria-pressed="true"]') !== null
  );
}
