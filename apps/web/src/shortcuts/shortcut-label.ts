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

const OTHER_NAMES: Record<string, string> = { Enter: "Enter", Backspace: "Backspace" };

export function comboKeys(combo: Combo, platform: Platform): string[] {
  const named = platform === "other" ? OTHER_NAMES[combo.key] : undefined;
  const key = named ?? MAC_SYMBOLS[combo.key] ?? combo.key;
  const mods =
    platform === "mac"
      ? [combo.ctrl && "⌃", combo.alt && "⌥", combo.shift && "⇧", combo.meta && "⌘"]
      : [combo.ctrl && "Ctrl", combo.meta && "Win", combo.alt && "Alt", combo.shift && "Shift"];

  return [...mods.filter((mark): mark is string => typeof mark === "string"), key];
}

export function comboLabel(combo: Combo, platform: Platform): string {
  const keys = comboKeys(combo, platform);

  return platform === "mac" ? keys.join("") : keys.join("+");
}
