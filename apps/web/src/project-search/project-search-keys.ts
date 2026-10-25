type KeyEvent = Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">;

export type MoveKey = "ArrowDown" | "ArrowUp" | "PageDown" | "PageUp";

export type OpenHow = "viewer" | "editor" | "insert";

export type ResultKey =
  | { kind: "move"; key: MoveKey }
  | { kind: "open"; how: OpenHow }
  | { kind: "none" };

const MOVE_KEYS: readonly string[] = ["ArrowDown", "ArrowUp", "PageDown", "PageUp"];

function isMoveKey(key: string): key is MoveKey {
  return MOVE_KEYS.includes(key);
}

export function hasCommand(event: Pick<KeyEvent, "metaKey" | "ctrlKey">, mac: boolean): boolean {
  return mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
}

/* ⌘⇧F on Mac, Ctrl+Shift+F elsewhere */
export function isProjectSearchKey(event: KeyEvent, mac: boolean): boolean {
  return (
    hasCommand(event, mac) && event.shiftKey && !event.altKey && event.key.toLowerCase() === "f"
  );
}

const PAGE_ROWS = 8;

/* -1 when there is nothing to select */
export function moveTarget(key: MoveKey, at: number, count: number): number {
  if (count === 0) {
    return -1;
  }

  switch (key) {
    case "ArrowDown": {
      return (at + 1) % count;
    }
    case "ArrowUp": {
      return (at - 1 + count) % count;
    }
    case "PageDown": {
      return Math.min(at + PAGE_ROWS, count - 1);
    }
    case "PageUp": {
      return Math.max(at - PAGE_ROWS, 0);
    }
  }
}

/* Home and End stay with the text box */
export function resultKey(event: KeyEvent, composing: boolean, mac: boolean): ResultKey {
  if (composing) {
    return { kind: "none" };
  }

  if (isMoveKey(event.key)) {
    return { kind: "move", key: event.key };
  }

  if (event.key !== "Enter") {
    return { kind: "none" };
  }

  if (hasCommand(event, mac)) {
    return { kind: "open", how: "editor" };
  }

  return { kind: "open", how: event.shiftKey ? "insert" : "viewer" };
}
