import type { CodeLine } from "../markdown/parse/markdown-tree.ts";

export const HIGHLIGHT_CACHE_SIZE = 50;

export type Lru<Value> = {
  get(key: string): Value | undefined;
  set(key: string, value: Value): void;
  size(): number;
};

/* Map order is use order */
export function createLru<Value>(limit: number): Lru<Value> {
  const held = new Map<string, Value>();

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
      held.delete(key);
      held.set(key, value);

      for (const oldest of held.keys()) {
        if (held.size <= limit) {
          break;
        }

        held.delete(oldest);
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

export const highlightCache = createLru<CodeLine[]>(HIGHLIGHT_CACHE_SIZE);

/* stale result never paints */
export function linesFor(
  key: string,
  cached: CodeLine[] | undefined,
  held: { key: string; lines: CodeLine[] } | null,
): CodeLine[] | null {
  if (cached !== undefined) {
    return cached;
  }

  return held !== null && held.key === key ? held.lines : null;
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
