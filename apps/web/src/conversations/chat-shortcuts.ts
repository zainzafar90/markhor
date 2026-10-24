export type ChatKey = Pick<
  KeyboardEvent,
  "key" | "code" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey"
>;

export type ChatShortcut =
  | { kind: "nth"; index: number }
  | { kind: "recent"; step: 1 | -1 }
  | { kind: "adjacent"; step: 1 | -1 };

const DIGIT = /^Digit([1-9])$/;

/* ⌘ on Mac, Ctrl elsewhere; Ctrl+Tab everywhere */
export function readChatShortcut(event: ChatKey, isMac: boolean): ChatShortcut | null {
  if (event.altKey) {
    return null;
  }

  if (event.key === "Tab" && event.ctrlKey && !event.metaKey) {
    return { kind: "recent", step: event.shiftKey ? -1 : 1 };
  }

  const command = isMac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;

  if (!command || event.shiftKey) {
    return null;
  }

  const digit = DIGIT.exec(event.code)?.[1];

  if (digit !== undefined) {
    return { kind: "nth", index: Number(digit) - 1 };
  }

  if (event.key === "ArrowUp" || event.key === "ArrowDown") {
    return { kind: "adjacent", step: event.key === "ArrowUp" ? -1 : 1 };
  }

  return null;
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
