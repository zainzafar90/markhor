export type Platform = "mac" | "other";

/* one normalised key combo; Mod is already resolved */
export type Combo = {
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  meta: boolean;
  key: string;
};

export type ParsedCombo = { ok: true; combo: Combo } | { ok: false; reason: string };

export type KeyEventLike = Pick<
  KeyboardEvent,
  "key" | "code" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey"
>;

type Modifier = "mod" | "ctrl" | "alt" | "shift" | "meta";

const MODIFIER_ALIASES: Record<string, Modifier> = {
  mod: "mod",
  ctrl: "ctrl",
  control: "ctrl",
  ctl: "ctrl",
  alt: "alt",
  option: "alt",
  opt: "alt",
  shift: "shift",
  meta: "meta",
  cmd: "meta",
  command: "meta",
  super: "meta",
  win: "meta",
};

const NAMED_KEYS: Record<string, string> = {
  space: "Space",
  enter: "Enter",
  return: "Enter",
  esc: "Escape",
  escape: "Escape",
  tab: "Tab",
  backspace: "Backspace",
  delete: "Delete",
  up: "ArrowUp",
  down: "ArrowDown",
  left: "ArrowLeft",
  right: "ArrowRight",
  arrowup: "ArrowUp",
  arrowdown: "ArrowDown",
  arrowleft: "ArrowLeft",
  arrowright: "ArrowRight",
  home: "Home",
  end: "End",
  pageup: "PageUp",
  pagedown: "PageDown",
  fn: "Fn",
  slash: "Slash",
  backslash: "Backslash",
  bracketleft: "BracketLeft",
  bracketright: "BracketRight",
  comma: "Comma",
  period: "Period",
  semicolon: "Semicolon",
  quote: "Quote",
  backquote: "Backquote",
  minus: "Minus",
  equal: "Equal",
};

/* bare modifiers never make a combo */
const MODIFIER_KEYS = new Set(["Shift", "Control", "Alt", "Meta", "AltGraph", "OS", "CapsLock"]);
const NAMED_CODES = new Set(Object.values(NAMED_KEYS));
const FUNCTION_KEY = /^F([1-9]|1[0-9])$/;

function canonicalKey(token: string): string | null {
  const lower = token.toLowerCase();
  const named = NAMED_KEYS[lower];

  if (named !== undefined) {
    return named;
  }

  if (/^[a-z0-9]$/.test(lower)) {
    return lower.toUpperCase();
  }

  const upper = token.toUpperCase();

  return FUNCTION_KEY.test(upper) ? upper : null;
}

function resolveModifier(modifier: Modifier, platform: Platform): Exclude<Modifier, "mod"> {
  if (modifier !== "mod") {
    return modifier;
  }

  return platform === "mac" ? "meta" : "ctrl";
}

export function parseCombo(text: string, platform: Platform): ParsedCombo {
  const tokens = text.trim().split(/[+-]/);
  const key = tokens.pop() ?? "";
  const combo: Combo = { ctrl: false, alt: false, shift: false, meta: false, key: "" };

  for (const token of tokens) {
    const modifier = MODIFIER_ALIASES[token.trim().toLowerCase()];

    if (modifier === undefined) {
      return { ok: false, reason: `"${token}" is not a modifier key` };
    }

    combo[resolveModifier(modifier, platform)] = true;
  }

  const named = canonicalKey(key.trim());

  if (named === null) {
    return { ok: false, reason: key === "" ? "No key named" : `"${key}" is not a key` };
  }

  return { ok: true, combo: { ...combo, key: named } };
}

/* platform-neutral: Mod is Command on a Mac, Control elsewhere */
export function serializeCombo(combo: Combo, platform: Platform): string {
  const mod = platform === "mac" ? combo.meta : combo.ctrl;
  const parts = [
    mod ? "Mod" : null,
    platform === "mac" && combo.ctrl ? "Ctrl" : null,
    platform === "other" && combo.meta ? "Meta" : null,
    combo.alt ? "Alt" : null,
    combo.shift ? "Shift" : null,
    combo.key,
  ];

  return parts.filter((part) => part !== null).join("+");
}

export function sameCombo(a: Combo, b: Combo): boolean {
  return (
    a.key === b.key &&
    a.ctrl === b.ctrl &&
    a.alt === b.alt &&
    a.shift === b.shift &&
    a.meta === b.meta
  );
}

function physicalKey(event: KeyEventLike): string | null {
  const letter = /^Key([A-Z])$/.exec(event.code)?.[1];

  if (letter !== undefined) {
    return /^[a-z]$/i.test(event.key) ? event.key.toUpperCase() : letter;
  }

  const digit = /^(?:Digit|Numpad)([0-9])$/.exec(event.code)?.[1];

  if (digit !== undefined) {
    return digit;
  }

  return canonicalKey(event.code) ?? canonicalKey(event.key);
}

/* null while only modifiers are down */
export function comboFromEvent(event: KeyEventLike): Combo | null {
  if (MODIFIER_KEYS.has(event.key)) {
    return null;
  }

  const key = physicalKey(event);

  if (key === null || !(NAMED_CODES.has(key) || /^[A-Z0-9]$/.test(key) || FUNCTION_KEY.test(key))) {
    return null;
  }

  return {
    ctrl: event.ctrlKey,
    alt: event.altKey,
    shift: event.shiftKey,
    meta: event.metaKey,
    key,
  };
}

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
