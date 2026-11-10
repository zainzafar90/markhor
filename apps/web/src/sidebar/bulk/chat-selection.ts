import { useSyncExternalStore } from "react";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";

export type BulkKind = "pin" | "unpin" | "archive";

export function toggledKey(held: ReadonlySet<string>, key: string): ReadonlySet<string> {
  const next = new Set(held);

  if (!next.delete(key)) {
    next.add(key);
  }

  return next;
}

/* chats a bulk action would change; unknown rows never */
export function bulkTargets(rows: readonly ChatRow[], kind: BulkKind): ChatRow[] {
  return rows.filter((row) => {
    if (!row.known) {
      return false;
    }

    return kind === "archive" || row.pinned === (kind === "unpin");
  });
}

let held: ReadonlySet<string> = new Set();
const listeners = new Set<() => void>();

function replace(next: ReadonlySet<string>): void {
  held = next;
  listeners.forEach((listener) => listener());
}

export const chatSelection = {
  get: (): ReadonlySet<string> => held,
  toggle: (key: string): void => replace(toggledKey(held, key)),
  /* drops these keys, e.g. after they were archived */
  drop: (keys: readonly string[]): void =>
    replace(new Set([...held].filter((key) => !keys.includes(key)))),
  clear: (): void => replace(new Set()),
  subscribe(listener: () => void): () => void {
    listeners.add(listener);

    return () => void listeners.delete(listener);
  },
};

export function useChatSelection(): ReadonlySet<string> {
  return useSyncExternalStore(chatSelection.subscribe, chatSelection.get);
}
