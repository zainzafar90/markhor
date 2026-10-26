import {
  ACTIONS,
  defaultCombo,
  type Action,
  type Bindings,
  type Group,
} from "./shortcut-actions.ts";
import { sameCombo, type Combo } from "./shortcut-combo.ts";
import type { CollisionEnv } from "./shortcut-collision.ts";
import { comboLabel } from "./shortcut-label.ts";
import { reservedKey } from "./shortcut-reserved.ts";

export type ShortcutRow = {
  action: Action;
  combo: Combo | null;
  /* empty when unassigned */
  keys: string;
  changed: boolean;
  appOnly: boolean;
};

export type RowGroup = { group: Group; rows: ShortcutRow[] };

const GROUP_ORDER: readonly Group[] = [
  "Chats",
  "Composer",
  "Search",
  "Panels",
  "Voice",
  "Desktop app",
];

const SYMBOLS = "⌃⌥⇧⌘";

function isChanged(combo: Combo | null, fallback: Combo | null): boolean {
  return combo === null || fallback === null ? combo !== fallback : !sameCombo(combo, fallback);
}

/* a browser tab may take the key before the page sees it */
export function isAppOnly(combo: Combo | null, env: CollisionEnv): boolean {
  return combo !== null && reservedKey(combo, env)?.kind === "browser";
}

export function shortcutRows(bindings: Bindings, env: CollisionEnv): ShortcutRow[] {
  return ACTIONS.map((action) => {
    const combo = bindings.get(action.id) ?? null;

    return {
      action,
      combo,
      keys: combo ? comboLabel(combo, env.platform) : "",
      changed: isChanged(combo, defaultCombo(action, env.platform)),
      appOnly: isAppOnly(combo, env),
    };
  });
}

export function groupRows(rows: readonly ShortcutRow[]): RowGroup[] {
  return GROUP_ORDER.map((group) => ({
    group,
    rows: rows.filter((row) => row.action.group === group),
  })).filter((each) => each.rows.length > 0);
}

function modifierWords(combo: Combo | null): string {
  if (combo === null) {
    return "";
  }

  const words = [
    combo.ctrl ? "ctrl control" : "",
    combo.alt ? "alt option" : "",
    combo.shift ? "shift" : "",
    combo.meta ? "cmd command" : "",
  ];

  return words.join(" ");
}

function matchesToken(row: ShortcutRow, token: string): boolean {
  const symbols = [...token].filter((char) => SYMBOLS.includes(char));

  if (symbols.length > 0) {
    const rest = [...token].filter((char) => !SYMBOLS.includes(char)).join("");

    return (
      symbols.every((symbol) => row.keys.includes(symbol)) && row.keys.toLowerCase().endsWith(rest)
    );
  }

  const haystack = [row.action.label, row.action.group, row.keys, modifierWords(row.combo)];

  return haystack.join(" ").toLowerCase().includes(token);
}

/* every word must match: label, group, keys or modifier names */
export function filterRows(rows: readonly ShortcutRow[], query: string): ShortcutRow[] {
  const tokens = query
    .toLowerCase()
    .split(/\s+/)
    .filter((token) => token !== "");

  return rows.filter((row) => tokens.every((token) => matchesToken(row, token)));
}
