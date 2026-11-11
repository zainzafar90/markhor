import type { CollisionEnv } from "./shortcut-collision.ts";
import { parseCombo, type Platform } from "./shortcut-combo.ts";
import { comboKeys, comboLabel } from "./shortcut-label.ts";

/* keys is combo text; shown is printed */
type FixedRow = { label: string; keys: string; shown: string; parts: string[] };

type Entry = { label: string; keys: string; only?: "mac" | "app" };

const ENTRIES: readonly Entry[] = [
  { label: "Send", keys: "Enter" },
  { label: "New line", keys: "Shift+Enter" },
  { label: "Close or cancel", keys: "Escape" },
  { label: "Move focus on", keys: "Tab" },
  { label: "Move focus back", keys: "Shift+Tab" },
  { label: "Copy", keys: "Mod+C" },
  { label: "Cut", keys: "Mod+X" },
  { label: "Paste", keys: "Mod+V" },
  { label: "Undo", keys: "Mod+Z" },
  { label: "Redo", keys: "Mod+Shift+Z" },
  { label: "Select all", keys: "Mod+A" },
  { label: "Send in comment and edit boxes", keys: "Mod+Enter" },
  { label: "Close the window", keys: "Mod+W", only: "app" },
  { label: "Quit", keys: "Mod+Q", only: "mac" },
  { label: "Hide Markhor", keys: "Mod+H", only: "mac" },
  { label: "Minimise", keys: "Mod+M", only: "mac" },
  { label: "Open settings", keys: "Mod+Comma", only: "mac" },
];

function shownOn(entry: Entry, platform: Platform): string {
  const parsed = parseCombo(entry.keys, platform);

  return parsed.ok ? comboLabel(parsed.combo, platform) : entry.keys;
}

function partsOn(entry: Entry, platform: Platform): string[] {
  const parsed = parseCombo(entry.keys, platform);

  return parsed.ok ? comboKeys(parsed.combo, platform) : [entry.keys];
}

function appliesTo(entry: Entry, env: CollisionEnv): boolean {
  if (entry.only === "mac") {
    return env.platform === "mac";
  }

  return entry.only === "app" ? env.desktopApp : true;
}

/* unrebindable keys count as taken */
export function fixedRows(env: CollisionEnv): FixedRow[] {
  return ENTRIES.filter((entry) => appliesTo(entry, env)).map((entry) => ({
    label: entry.label,
    keys: entry.keys,
    shown: shownOn(entry, env.platform),
    parts: partsOn(entry, env.platform),
  }));
}
