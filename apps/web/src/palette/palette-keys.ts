import { rovingIndex } from "../ui/roving-keys.ts";

export type ListKey = "ArrowDown" | "ArrowUp" | "Home" | "End" | "PageDown" | "PageUp";

const LIST_KEYS: readonly string[] = ["ArrowDown", "ArrowUp", "Home", "End", "PageDown", "PageUp"];

export const PAGE_SIZE = 8;

export function isListKey(key: string): key is ListKey {
  return LIST_KEYS.includes(key);
}

function enabledFrom(start: number, step: 1 | -1, disabled: readonly boolean[]): number {
  for (let at = start; at >= 0 && at < disabled.length; at += step) {
    if (!disabled[at]) {
      return at;
    }
  }

  return -1;
}

/* a page jump clamps, then settles on the nearest enabled row */
function pageIndex(key: "PageDown" | "PageUp", active: number, disabled: readonly boolean[]) {
  const forward = key === "PageDown";
  const target = forward
    ? Math.min(active + PAGE_SIZE, disabled.length - 1)
    : Math.max(active - PAGE_SIZE, 0);
  const near = enabledFrom(target, forward ? 1 : -1, disabled);

  return near === -1 ? enabledFrom(target, forward ? -1 : 1, disabled) : near;
}

/* -1 when no row is enabled */
export function nextActive(key: ListKey, active: number, disabled: readonly boolean[]): number {
  if (!disabled.includes(false)) {
    return -1;
  }

  if (key === "PageDown" || key === "PageUp") {
    return pageIndex(key, Math.max(active, 0), disabled);
  }

  return rovingIndex(key, active, disabled);
}

/* keeps the active row valid as rows change */
export function settleActive(active: number, disabled: readonly boolean[]): number {
  if (active >= 0 && active < disabled.length && !disabled[active]) {
    return active;
  }

  return enabledFrom(0, 1, disabled);
}

export type PaletteKey =
  | { kind: "move"; key: ListKey }
  | { kind: "pick" }
  | { kind: "back" }
  | { kind: "none" };

/* an IME owns every key while composing */
export function paletteKey(key: string, composing: boolean, canGoBack: boolean): PaletteKey {
  if (composing) {
    return { kind: "none" };
  }

  if (isListKey(key)) {
    return { kind: "move", key };
  }

  if (key === "Enter") {
    return { kind: "pick" };
  }

  return key === "Backspace" && canGoBack ? { kind: "back" } : { kind: "none" };
}
