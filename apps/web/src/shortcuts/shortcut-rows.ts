import {
  ACTIONS,
  defaultCombo,
  defaultSecond,
  secondSlot,
  type Action,
  type Bindings,
  type Group,
} from "./shortcut-actions.ts";
import { sameCombo, type Combo } from "./shortcut-combo.ts";
import type { CollisionEnv } from "./shortcut-collision.ts";
import { comboLabel } from "./shortcut-label.ts";
import { reservedKey } from "./shortcut-reserved.ts";

type ShortcutRow = {
  action: Action;
  combo: Combo | null;
  second: Combo | null;
  /* empty when unassigned */
  keys: string;
  secondKeys: string;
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
  "Scripts",
];

const SYMBOLS = "⌃⌥⇧⌘";

function isChanged(combo: Combo | null, fallback: Combo | null): boolean {
  return combo === null || fallback === null ? combo !== fallback : !sameCombo(combo, fallback);
}

/* browser tabs may take the key first */
export function isAppOnly(combo: Combo | null, env: CollisionEnv): boolean {
  return combo !== null && reservedKey(combo, env)?.kind === "browser";
}

export function shortcutRows(
  bindings: Bindings,
  env: CollisionEnv,
  extra: readonly Action[] = [],
): ShortcutRow[] {
  return [...ACTIONS, ...extra].map((action) => {
    const combo = bindings.get(action.id) ?? null;
    const second = bindings.get(secondSlot(action.id)) ?? null;

    return {
      action,
      combo,
      second,
      keys: combo ? comboLabel(combo, env.platform) : "",
      secondKeys: second ? comboLabel(second, env.platform) : "",
      changed:
        isChanged(combo, defaultCombo(action, env.platform)) ||
        isChanged(second, defaultSecond(action, env.platform)),
      appOnly: isAppOnly(combo, env) || isAppOnly(second, env),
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

    return [row.keys, row.secondKeys].some(
      (keys) =>
        symbols.every((symbol) => keys.includes(symbol)) && keys.toLowerCase().endsWith(rest),
    );
  }

  const haystack = [
    row.action.label,
    row.action.group,
    row.keys,
    row.secondKeys,
    modifierWords(row.combo),
    modifierWords(row.second),
  ];

  return haystack.join(" ").toLowerCase().includes(token);
}

/* each word matches label, group, keys or modifiers */
export function filterRows(rows: readonly ShortcutRow[], query: string): ShortcutRow[] {
  const tokens = query
    .toLowerCase()
    .split(/\s+/)
    .filter((token) => token !== "");

  return rows.filter((row) => tokens.every((token) => matchesToken(row, token)));
}
