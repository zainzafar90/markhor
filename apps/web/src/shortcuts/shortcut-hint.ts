import type { ActionId, Bindings } from "./shortcut-actions.ts";
import type { Combo, Platform } from "./shortcut-combo.ts";
import { comboLabel } from "./shortcut-label.ts";

/* cap is what the eye reads, aria what aria-keyshortcuts reads */
export type Hint = { cap: string; aria: string };

const ARIA_KEYS: Record<string, string> = {
  Slash: "/",
  Backslash: "\\",
  BracketLeft: "[",
  BracketRight: "]",
  Comma: ",",
  Period: ".",
  Semicolon: ";",
  Quote: "'",
  Backquote: "`",
  Minus: "-",
  Equal: "=",
};

function ariaOf(combo: Combo): string {
  const parts = [
    combo.ctrl ? "Control" : null,
    combo.alt ? "Alt" : null,
    combo.shift ? "Shift" : null,
    combo.meta ? "Meta" : null,
    ARIA_KEYS[combo.key] ?? combo.key,
  ];

  return parts.filter((part) => part !== null).join("+");
}

export function withHint(label: string, hint: Hint | null): string {
  return hint === null ? label : `${label} (${hint.cap})`;
}

/* null when the action is unassigned */
export function hintOf(bindings: Bindings, id: ActionId, platform: Platform): Hint | null {
  const combo = bindings.get(id) ?? null;

  return combo === null ? null : { cap: comboLabel(combo, platform), aria: ariaOf(combo) };
}
