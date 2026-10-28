import type { ActionId, Bindings } from "../shortcuts/shortcut-actions.ts";
import type { Combo } from "../shortcuts/shortcut-combo.ts";
import { findAction } from "../shortcuts/shortcut-match.ts";

export type ChatKey = Pick<
  KeyboardEvent,
  "key" | "code" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey"
>;

export type ChatShortcut =
  | { kind: "nth"; index: number }
  | { kind: "recent"; step: 1 | -1 }
  | { kind: "adjacent"; step: 1 | -1 };

const JUMP = /^chat\.jump\.([1-9])$/;

function shortcutOf(id: ActionId): ChatShortcut | null {
  const digit = JUMP.exec(id)?.[1];

  if (digit !== undefined) {
    return { kind: "nth", index: Number(digit) - 1 };
  }

  switch (id) {
    case "chat.recent.next": {
      return { kind: "recent", step: 1 };
    }
    case "chat.recent.previous": {
      return { kind: "recent", step: -1 };
    }
    case "chat.above": {
      return { kind: "adjacent", step: -1 };
    }
    case "chat.below": {
      return { kind: "adjacent", step: 1 };
    }
    default: {
      return null;
    }
  }
}

export function readChatShortcut(event: ChatKey, bindings: Bindings): ChatShortcut | null {
  const id = findAction(event, bindings);

  return id === null ? null : shortcutOf(id);
}

const HELD: Record<string, "ctrl" | "alt" | "shift" | "meta"> = {
  Control: "ctrl",
  Alt: "alt",
  Shift: "shift",
  Meta: "meta",
};

/* cycles commit on modifier or key release */
export function releasesCycle(key: string, recentKey: Combo | null): boolean {
  if (recentKey === null) {
    return false;
  }

  if (!recentKey.ctrl && !recentKey.alt && !recentKey.meta) {
    return key === recentKey.key;
  }

  const modifier = HELD[key];

  return modifier !== undefined && modifier !== "shift" && recentKey[modifier];
}

/* sidebar targets: nth row, or the row above or below */
export function sidebarTarget(
  shortcut: Exclude<ChatShortcut, { kind: "recent" }>,
  chats: readonly string[],
  selected: string | null,
): string | null {
  if (shortcut.kind === "nth") {
    return chats[shortcut.index] ?? null;
  }

  const index = selected === null ? -1 : chats.indexOf(selected);

  if (index === -1) {
    return (shortcut.step === 1 ? chats[0] : chats.at(-1)) ?? null;
  }

  return chats[Math.min(Math.max(index + shortcut.step, 0), chats.length - 1)] ?? null;
}

/* most recent first, without repeats */
export function rememberRecent(recent: readonly string[], id: string): string[] {
  return [id, ...recent.filter((other) => other !== id)];
}

/* the position while Ctrl stays held */
export function cycleRecent(length: number, cursor: number, step: 1 | -1): number {
  if (length === 0) {
    return 0;
  }

  return (((cursor + step) % length) + length) % length;
}
