import { parseCombo, sameCombo, type Combo, type Platform } from "./shortcut-combo.ts";

export type ReservedKind = "fixed" | "os" | "browser";

export type Reserved = { kind: ReservedKind; reason: string };

type Row = readonly [text: string, reason: string];

const FIXED_REASON = "Fixed in Zenro and cannot be changed";

/* keys Zenro itself never lets go of */
const FIXED: readonly string[] = [
  "Enter",
  "Shift+Enter",
  "Escape",
  "Tab",
  "Shift+Tab",
  "Mod+C",
  "Mod+V",
  "Mod+X",
  "Mod+Z",
  "Mod+Shift+Z",
  "Mod+A",
];

const MAC_OS: readonly Row[] = [
  ["Fn", "Fn Fn starts macOS Dictation"],
  ["Mod+Space", "Spotlight uses this on macOS"],
  ["Ctrl+Space", "macOS uses this to switch input source"],
  ["Mod+Alt+Space", "macOS uses this for Finder search"],
  ["Mod+Tab", "macOS uses this to switch apps"],
  ["Mod+Q", "Quits the app on macOS"],
  ["Mod+H", "Hides the app on macOS"],
  ["Mod+M", "Minimises the window on macOS"],
  ["Mod+Comma", "Opens Settings on macOS"],
  ["Mod+Alt+Escape", "macOS uses this to force quit"],
  ["Mod+Shift+3", "macOS uses this for screenshots"],
  ["Mod+Shift+4", "macOS uses this for screenshots"],
  ["Mod+Shift+5", "macOS uses this for screenshots"],
];

const OTHER_OS: readonly Row[] = [
  ["Alt+Tab", "The system uses this to switch windows"],
  ["Alt+F4", "The system uses this to close a window"],
  ["Alt+Space", "The system uses this for the window menu"],
  ["Ctrl+Escape", "The system uses this for the Start menu"],
  ["Ctrl+Shift+Escape", "The system uses this for the task manager"],
  ["Ctrl+Alt+Delete", "The system uses this for the security screen"],
];

/* the desktop app's menu owns this, a tab's browser may too */
const WINDOW_CLOSE = "Mod+W";

const BROWSER: readonly string[] = [
  "Mod+W",
  "Mod+T",
  "Mod+N",
  "Mod+L",
  "Mod+R",
  "Mod+P",
  "Mod+D",
  "Mod+J",
  "Mod+Shift+T",
  "Mod+Shift+N",
  "Mod+Shift+W",
  "Mod+Shift+R",
  "Mod+Shift+BracketLeft",
  "Mod+Shift+BracketRight",
  "Mod+1",
  "Mod+2",
  "Mod+3",
  "Mod+4",
  "Mod+5",
  "Mod+6",
  "Mod+7",
  "Mod+8",
  "Mod+9",
  "F5",
  "F11",
  "F12",
];

function listed(rows: readonly string[], combo: Combo, platform: Platform): boolean {
  return rows.some((text) => {
    const parsed = parseCombo(text, platform);

    return parsed.ok && sameCombo(parsed.combo, combo);
  });
}

function reasonOf(rows: readonly Row[], combo: Combo, platform: Platform): string | null {
  const row = rows.find(([text]) => {
    const parsed = parseCombo(text, platform);

    return parsed.ok && sameCombo(parsed.combo, combo);
  });

  return row?.[1] ?? null;
}

export const BROWSER_NOTE = "Your browser may take this first; the desktop app gets it";

/* fixed and OS keys always count; browser keys only in a tab */
export function reservedKey(
  combo: Combo,
  env: { platform: Platform; desktopApp: boolean },
): Reserved | null {
  const { platform } = env;

  if (listed(FIXED, combo, platform)) {
    return { kind: "fixed", reason: FIXED_REASON };
  }

  const os = reasonOf(platform === "mac" ? MAC_OS : OTHER_OS, combo, platform);

  if (os !== null) {
    return { kind: "os", reason: os };
  }

  if (platform === "other" && combo.meta) {
    return { kind: "os", reason: "Windows key shortcuts belong to the system" };
  }

  if (env.desktopApp && listed([WINDOW_CLOSE], combo, platform)) {
    return { kind: "fixed", reason: "Closes the window in the desktop app" };
  }

  if (!env.desktopApp && listed(BROWSER, combo, platform)) {
    return { kind: "browser", reason: BROWSER_NOTE };
  }

  return null;
}
