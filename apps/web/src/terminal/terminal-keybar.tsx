import type { ReactElement } from "react";

import { BAR_KEYS, type BarKey, type Mods } from "./terminal-keys.ts";

const LABELS: Record<BarKey, string> = {
  esc: "Esc",
  tab: "Tab",
  up: "↑",
  down: "↓",
  left: "←",
  right: "→",
  "|": "|",
  "~": "~",
  "/": "/",
  "-": "-",
};

const SPOKEN: Partial<Record<BarKey, string>> = {
  up: "Up arrow",
  down: "Down arrow",
  left: "Left arrow",
  right: "Right arrow",
  esc: "Escape",
};

/* the phone keyboard has none of these keys */
export function TerminalKeyBar(props: {
  mods: Mods;
  typing: boolean;
  onKey(key: BarKey): void;
  onToggleMod(which: keyof Mods): void;
  onPaste(): void;
  onToggleTyping(): void;
}): ReactElement {
  const sticky = (which: keyof Mods, label: string): ReactElement => (
    <button
      type="button"
      className="terminal-key"
      aria-pressed={props.mods[which]}
      onClick={() => props.onToggleMod(which)}
    >
      {label}
    </button>
  );

  return (
    <div
      className="terminal-keybar"
      role="toolbar"
      aria-label="Terminal keys"
      onMouseDown={(event) => event.preventDefault()}
    >
      <button
        type="button"
        className="terminal-key terminal-key-mode"
        aria-pressed={props.typing}
        onClick={props.onToggleTyping}
      >
        {props.typing ? "View" : "Type"}
      </button>
      {sticky("ctrl", "Ctrl")}
      {sticky("alt", "Alt")}
      {BAR_KEYS.map((key) => (
        <button
          key={key}
          type="button"
          className="terminal-key"
          aria-label={SPOKEN[key]}
          onClick={() => props.onKey(key)}
        >
          {LABELS[key]}
        </button>
      ))}
      <button type="button" className="terminal-key" onClick={props.onPaste}>
        Paste
      </button>
    </div>
  );
}
