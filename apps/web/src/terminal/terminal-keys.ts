export type Mods = { ctrl: boolean; alt: boolean };

export const NO_MODS: Mods = { ctrl: false, alt: false };

export const BAR_KEYS = ["esc", "tab", "up", "down", "left", "right", "|", "~", "/", "-"] as const;

export type BarKey = (typeof BAR_KEYS)[number];

const ARROW_FINAL: Record<"up" | "down" | "right" | "left", string> = {
  up: "A",
  down: "B",
  right: "C",
  left: "D",
};

const PLAIN: Record<"esc" | "tab" | "|" | "~" | "/" | "-", string> = {
  esc: "\x1b",
  tab: "\t",
  "|": "|",
  "~": "~",
  "/": "/",
  "-": "-",
};

function isArrow(key: BarKey): key is keyof typeof ARROW_FINAL {
  return key in ARROW_FINAL;
}

/* xterm modifier parameter: 1 + shift 1, alt 2, ctrl 4 */
function modifierCode(mods: Mods): number {
  return 1 + (mods.alt ? 2 : 0) + (mods.ctrl ? 4 : 0);
}

function arrowText(key: keyof typeof ARROW_FINAL, mods: Mods, appCursor: boolean): string {
  const final = ARROW_FINAL[key];

  if (mods.ctrl || mods.alt) {
    return `\x1b[1;${modifierCode(mods)}${final}`;
  }

  return appCursor ? `\x1bO${final}` : `\x1b[${final}`;
}

export function barKeyText(key: BarKey, mods: Mods, appCursor: boolean): string {
  if (isArrow(key)) {
    return arrowText(key, mods, appCursor);
  }

  return modifiedText(PLAIN[key], mods);
}

function controlOf(char: string): string | null {
  const code = char.toUpperCase().charCodeAt(0);

  if (code >= 0x40 && code <= 0x5f) {
    return String.fromCharCode(code - 0x40);
  }

  return null;
}

/* only a single typed character takes sticky modifiers */
export function modifiedText(text: string, mods: Mods): string {
  if (Array.from(text).length !== 1) {
    return text;
  }

  const controlled = mods.ctrl ? (controlOf(text) ?? text) : text;

  return mods.alt ? `\x1b${controlled}` : controlled;
}

export function toggleMod(mods: Mods, which: keyof Mods): Mods {
  return { ...mods, [which]: !mods[which] };
}
