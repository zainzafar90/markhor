import type { Combo, Platform } from "./shortcut-combo.ts";

const MAC_SYMBOLS: Record<string, string> = {
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
  Enter: "↵",
  Escape: "Esc",
  Backspace: "⌫",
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

export function comboLabel(combo: Combo, platform: Platform): string {
  const key = MAC_SYMBOLS[combo.key] ?? combo.key;

  if (platform === "mac") {
    const marks = [
      combo.ctrl ? "⌃" : "",
      combo.alt ? "⌥" : "",
      combo.shift ? "⇧" : "",
      combo.meta ? "⌘" : "",
    ];

    return `${marks.join("")}${key}`;
  }

  const parts = [
    combo.ctrl ? "Ctrl" : null,
    combo.meta ? "Win" : null,
    combo.alt ? "Alt" : null,
    combo.shift ? "Shift" : null,
    key,
  ];

  return parts.filter((part) => part !== null).join("+");
}
