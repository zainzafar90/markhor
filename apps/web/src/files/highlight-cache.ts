import type { CodeLine } from "../markdown/parse/markdown-tree.ts";

export const HIGHLIGHT_CACHE_SIZE = 50;

/* measured heap per source char of highlighted lines */
export const BYTES_PER_SOURCE_CHAR = 20;

export const HIGHLIGHT_CACHE_BYTES = 24 * 1024 * 1024;

export type Lru<Value> = {
  get(key: string): Value | undefined;
  set(key: string, value: Value): void;
  size(): number;
};

export type Budget<Value> = { max: number; weigh(value: Value): number };

/* Map order is use order */
export function createLru<Value>(limit: number, budget?: Budget<Value>): Lru<Value> {
  const held = new Map<string, Value>();
  let bytes = 0;

  function weight(value: Value): number {
    return budget === undefined ? 0 : budget.weigh(value);
  }

  function over(): boolean {
    return held.size > limit || (budget !== undefined && bytes > budget.max);
  }

  function drop(key: string): void {
    const value = held.get(key);

    if (value !== undefined) {
      bytes -= weight(value);
      held.delete(key);
    }
  }

  return {
    get(key) {
      const value = held.get(key);

      if (value !== undefined) {
        held.delete(key);
        held.set(key, value);
      }

      return value;
    },
    set(key, value) {
      drop(key);

      if (budget !== undefined && weight(value) > budget.max) {
        return;
      }

      held.set(key, value);
      bytes += weight(value);

      for (const oldest of held.keys()) {
        if (!over()) {
          break;
        }

        drop(oldest);
      }
    },
    size: () => held.size,
  };
}

function hashText(text: string): string {
  let hash = 0x811c9dc5;

  for (let at = 0; at < text.length; at += 1) {
    hash = Math.imul(hash ^ text.charCodeAt(at), 0x01000193);
  }

  return (hash >>> 0).toString(36);
}

export function highlightKey(path: string, language: string | null, text: string): string {
  return `${path}\n${language ?? ""}\n${text.length}\n${hashText(text)}`;
}

export type Highlighted = { text: string; lines: CodeLine[] };

export const highlightCache = createLru<Highlighted>(HIGHLIGHT_CACHE_SIZE, {
  max: HIGHLIGHT_CACHE_BYTES,
  weigh: (entry) => entry.text.length * BYTES_PER_SOURCE_CHAR,
});

/* hash alone cannot prove same text */
export function cachedLines(key: string, text: string): CodeLine[] | undefined {
  const entry = highlightCache.get(key);

  return entry !== undefined && entry.text === text ? entry.lines : undefined;
}

/* stale result never paints */
export function linesFor(
  key: string,
  text: string,
  held: { key: string; text: string; lines: CodeLine[] } | null,
): CodeLine[] | null {
  return held !== null && held.key === key && held.text === text ? held.lines : null;
}

export function createWarnOnce(warn: (message: string, cause: unknown) => void) {
  let warned = false;

  return (cause: unknown): void => {
    if (!warned) {
      warned = true;
      warn("markhor: file highlighting is off; showing plain text", cause);
    }
  };
}
